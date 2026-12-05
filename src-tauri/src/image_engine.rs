use crate::{core::Core, model_library};
use base64::Engine;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

mod catalog;
pub(crate) mod edit;
pub(crate) mod ip_adapter;
pub use ip_adapter::IpAdapter;
pub use edit::{image_edit_source,image_edit_mask};
mod queue;
pub use catalog::image_model_catalog;
pub(crate) mod reference;
pub use reference::{image_reference, ImageReference};
mod cleanup;
pub use queue::{image_generate_batch, image_resume, BatchInfo};
mod workspace;
pub use workspace::*;

type Result<T> = std::result::Result<T, String>;
const RUNTIME: &str = include_str!("../image-runtime.json");
const MAX_IMAGE: u64 = 24 * 1024 * 1024;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ImageLora {
    pub path: String,
    pub strength: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ImageRequest {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conditioning: Vec<IpAdapter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip_adapter: Option<IpAdapter>,
    #[serde(default, skip_serializing_if = "ImageBackend::is_auto")]
    pub engine: ImageBackend,
    #[serde(default, skip_serializing_if = "is_false")]
    pub vae_on_cpu: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<ImageReference>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub loras: Vec<ImageLora>,
    pub model_path: String,
    pub prompt: String,
    pub negative_prompt: String,
    pub width: u32,
    pub height: u32,
    pub steps: u32,
    pub guidance: f32,
    pub seed: u32,
    pub sampler: String,
}

impl ImageRequest {
    pub(crate) fn adapters(&self) -> impl Iterator<Item=&IpAdapter> { self.ip_adapter.iter().chain(self.conditioning.iter()) }
    pub(crate) fn adapters_mut(&mut self) -> impl Iterator<Item=&mut IpAdapter> { self.ip_adapter.iter_mut().chain(self.conditioning.iter_mut()) }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImageBackend {
    #[default]
    Auto,
    Vulkan,
    Comfy,
}

pub(crate) struct NativeVideoRequest {
    pub loras: Vec<ImageLora>,
    pub source_path: Option<String>,
    pub model_path: String,
    pub encoder_path: String,
    pub vae_path: String,
    pub prompt: String,
    pub negative_prompt: String,
    pub width: u32,
    pub height: u32,
    pub frames: u32,
    pub steps: u32,
    pub guidance: f32,
    pub seed: u32,
    pub fps: u32,
}
impl ImageBackend {
    fn is_auto(&self) -> bool {
        *self == Self::Auto
    }
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageJob {
    #[serde(default)]
    pub restricted: bool,
    #[serde(default, skip_deserializing)]
    pub locked: bool,
    #[serde(default)]
    pub batch: Option<BatchInfo>,
    #[serde(default)]
    pub sampling_steps: Option<u32>,
    pub id: String,
    pub request: ImageRequest,
    pub status: String,
    pub phase: String,
    pub step: u32,
    pub hashed_bytes: u64,
    pub model_bytes: u64,
    pub model_sha256: Option<String>,
    pub runtime: String,
    pub device: String,
    pub created_at: String,
    pub elapsed_ms: u64,
    pub error: Option<String>,
    pub output: Option<String>,
    pub saved_path: Option<String>,
    pub log_tail: String,
    #[serde(default)]
    pub saved_binding: Option<String>,
    #[serde(default)]
    pub working_directory: Option<String>,
    #[serde(default)]
    pub discarded: bool,
    #[serde(default)]
    pub started_at: Option<String>,
    #[serde(default)]
    pub finished_at: Option<String>,
    #[serde(default)]
    pub queue_position: Option<usize>,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageProbe {
    pub ready: bool,
    pub family: Option<String>,
    pub model_bytes: Option<u64>,
    pub missing: Vec<String>,
    pub runtime: String,
    pub device: Option<String>,
    pub vram_bytes: Option<u64>,
    pub model_license: String,
    pub runtime_license: String,
}
struct State {
    db: Connection,
    jobs: Vec<ImageJob>,
    workspace: ImageWorkspace,
    recovery_available: bool,
    queue: std::collections::VecDeque<queue::PreparedImage>,
}
struct Active {
    thread: JoinHandle<()>,
}
pub struct ImageEngine {
    pub(crate) benchmarks: Arc<crate::benchmarks::Benchmarks>,
    state: Mutex<State>,
    active: Mutex<Option<Active>>,
    running: Mutex<Option<(String, Arc<AtomicBool>)>>,
    config: PathBuf,
    runtime: PathBuf,
    comfy: Arc<crate::comfy::Comfy>,
    stopped: AtomicBool,
}

fn is_false(value: &bool) -> bool {
    !*value
}
// SDXL adapter limits, not a promise that every GPU has enough memory.
pub(crate) fn valid_dimensions(width: u32, height: u32) -> bool {
    (256..=4096).contains(&width)
        && (256..=4096).contains(&height)
        && width % 64 == 0
        && height % 64 == 0
        && u64::from(width) * u64::from(height) <= 4_194_304
}
fn admission_ram(model_bytes: u64) -> u64 {
    model_bytes.saturating_add(1024 * 1024 * 1024)
}
fn keep_comfy_route_for_auto(has_nvidia: bool, checkpoint_registered: bool, comfy_ready: bool) -> bool {
    checkpoint_registered && (comfy_ready || has_nvidia)
}
pub(crate) fn validate(request: &ImageRequest) -> Result<()> {
    if request.adapters().count() > 16 { return Err("image_ip_adapter_parameters".into()); }
    for adapter in request.adapters() {
        ip_adapter::validate(adapter)?;
        if request.reference.is_some() || request.engine == ImageBackend::Vulkan || (!request.model_path.is_empty() && !request.model_path.to_ascii_lowercase().ends_with(".safetensors")) {
            return Err("image_ip_adapter_backend".into());
        }
    }
    if let Some(reference) = &request.reference {
        reference::validate(reference, request.width, request.height)?;
    }
    if request.prompt.trim().is_empty()
        || request.prompt.len() > 4000
        || request.negative_prompt.len() > 4000
        || request.prompt.contains('\0')
        || request.negative_prompt.contains('\0')
    {
        return Err("image_prompt".into());
    }
    if !valid_dimensions(request.width, request.height) {
        return Err("image_dimensions".into());
    }
    if !(1..=60).contains(&request.steps)
        || !request.guidance.is_finite()
        || !(1.0..=20.0).contains(&request.guidance)
        || !["euler", "dpm++2m"].contains(&request.sampler.as_str())
    {
        return Err("image_parameters".into());
    }
    if request.loras.len() > 8
        || request.loras.iter().any(|lora| {
            lora.path.trim().is_empty()
                || !lora.strength.is_finite()
                || !(-2.0..=2.0).contains(&lora.strength)
        })
    {
        return Err("image_lora".into());
    }
    Ok(())
}
fn persist(state: &State, job: &ImageJob) -> Result<()> {
    state
        .db
        .execute(
            "INSERT OR REPLACE INTO image_jobs VALUES(?1,?2)",
            params![
                job.id,
                serde_json::to_string(job).map_err(|_| "image_storage")?
            ],
        )
        .map_err(|_| "image_storage")?;
    Ok(())
}
fn read_locked(path: &Path) -> Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    model_library::no_links(path).map_err(|_| "image_path")?;
    let file = OpenOptions::new()
        .read(true)
        .share_mode(1)
        .custom_flags(0x00200000)
        .open(path)
        .map_err(|_| "image_path")?;
    use std::os::windows::fs::MetadataExt;
    let meta = file.metadata().map_err(|_| "image_path")?;
    if !meta.is_file() || meta.file_attributes() & 0x400 != 0 {
        return Err("image_path".into());
    }
    Ok(file)
}
fn sha(
    file: &mut File,
    cancel: Option<&AtomicBool>,
    mut progress: impl FnMut(u64),
) -> Result<String> {
    let mut digest = Sha256::new();
    let mut buffer = vec![0; 1024 * 1024];
    let mut bytes = 0;
    loop {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err("image_cancelled".into());
        }
        let n = file.read(&mut buffer).map_err(|_| "image_path")?;
        if n == 0 {
            break;
        }
        digest.update(&buffer[..n]);
        bytes += n as u64;
        progress(bytes);
    }
    Ok(format!("{:x}", digest.finalize()))
}
pub(crate) fn model_parts(path: &Path) -> Result<(u64, Vec<String>)> {
    model_library::no_links(path).map_err(|_| "image_path")?;
    let mut budget = 16 * 1024 * 1024;
    if model_library::safetensors(path, &mut budget).map_err(|_| "image_structure")?
        != (true, false)
    {
        return Err("image_structure".into());
    }
    let mut file = read_locked(path)?;
    let bytes = file.metadata().map_err(|_| "image_path")?.len();
    let mut length = [0; 8];
    file.read_exact(&mut length)
        .map_err(|_| "image_structure")?;
    let size = u64::from_le_bytes(length);
    if size > 16 * 1024 * 1024 {
        return Err("image_structure".into());
    }
    let mut header = vec![0; size as usize];
    file.read_exact(&mut header)
        .map_err(|_| "image_structure")?;
    let header: Value = serde_json::from_slice(&header).map_err(|_| "image_structure")?;
    let required = [
        (
            "SDXL UNet",
            "model.diffusion_model.input_blocks.0.0.weight",
            vec![320, 4, 3, 3],
        ),
        (
            "CLIP-L",
            "conditioner.embedders.0.transformer.text_model.embeddings.token_embedding.weight",
            vec![49408, 768],
        ),
        (
            "CLIP-G",
            "conditioner.embedders.1.model.token_embedding.weight",
            vec![49408, 1280],
        ),
        (
            "VAE encoder",
            "first_stage_model.encoder.conv_in.weight",
            vec![128, 3, 3, 3],
        ),
        (
            "VAE decoder",
            "first_stage_model.decoder.conv_out.weight",
            vec![3, 128, 3, 3],
        ),
    ];
    let missing = required
        .iter()
        .filter(|(_, key, shape)| header[*key]["shape"] != serde_json::json!(shape))
        .map(|(name, _, _)| (*name).into())
        .collect();
    Ok((bytes, missing))
}
fn runtime_files(runtime: &Path) -> Result<Vec<File>> {
    model_library::no_links(runtime).map_err(|_| "image_runtime_missing")?;
    let manifest: Value = serde_json::from_str(RUNTIME).map_err(|_| "image_runtime_invalid")?;
    let hashes = manifest["files"]
        .as_object()
        .ok_or("image_runtime_invalid")?;
    // Prevent backend auto-discovery from loading a DLL added beside the trusted files.
    for entry in fs::read_dir(runtime).map_err(|_| "image_runtime_missing")? {
        let name = entry
            .map_err(|_| "image_runtime_invalid")?
            .file_name()
            .to_string_lossy()
            .to_string();
        if !hashes.contains_key(&name) {
            return Err("image_runtime_invalid".into());
        }
    }
    let mut locks = Vec::new();
    for (name, expected) in hashes {
        let mut file = read_locked(&runtime.join(name)).map_err(|_| "image_runtime_missing")?;
        if sha(&mut file, None, |_| {})? != expected.as_str().unwrap_or("") {
            return Err("image_runtime_invalid".into());
        }
        locks.push(file);
    }
    Ok(locks)
}
fn command(runtime: &Path) -> Command {
    let mut command = Command::new(runtime.join("sd-cli.exe"));
    command
        .current_dir(runtime)
        .stdin(Stdio::null())
        .env_clear();
    for key in [
        "SystemRoot",
        "WINDIR",
        "TEMP",
        "TMP",
        "LOCALAPPDATA",
        "APPDATA",
        "USERPROFILE",
    ] {
        if let Some(value) = std::env::var_os(key) {
            command.env(key, value);
        }
    }
    let windows = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    command.env("PATH", windows.join("System32"));
    crate::hardware::hide_console(&mut command);
    command
}
fn select_vulkan_device(output: &str, vendors: &[&str]) -> Option<String> {
    let devices: Vec<_> = output
        .lines()
        .filter(|line| line.starts_with("Vulkan") && line.contains('\t'))
        .collect();
    for vendor in vendors {
        if let Some(device) = devices
            .iter()
            .find(|line| line.to_ascii_lowercase().contains(&vendor.to_ascii_lowercase()))
        {
            return Some((*device).to_owned());
        }
    }
    devices.first().map(|device| (*device).to_owned())
}
fn devices(runtime: &Path, vendors: &[&str]) -> Result<String> {
    let mut child = command(runtime)
        .arg("--list-devices")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "image_runtime_start")?;
    let _group = match ProcessGroup::attach(&child) {
        Ok(group) => group,
        Err(error) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error);
        }
    };
    let stdout = child.stdout.take().ok_or("image_runtime_start")?;
    let reader = std::thread::spawn(move || {
        let mut output = String::new();
        let _ = stdout.take(32 * 1024).read_to_string(&mut output);
        output
    });
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|_| "image_runtime_start")? {
            break status;
        }
        if started.elapsed() > Duration::from_secs(15) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = reader.join();
            return Err("image_runtime_timeout".into());
        }
        std::thread::sleep(Duration::from_millis(30));
    };
    let output = reader.join().map_err(|_| "image_runtime_start")?;
    if !status.success() {
        return Err("image_runtime_start".into());
    }
    select_vulkan_device(&output, vendors).ok_or_else(|| "image_gpu".into())
}
pub(crate) struct ProcessGroup(windows_sys::Win32::Foundation::HANDLE);
// The owned Windows job handle may be moved between threads; access remains serialized by its owner.
unsafe impl Send for ProcessGroup {}
impl ProcessGroup {
    pub(crate) fn peak_memory(&self) -> Option<u64> {
        use windows_sys::Win32::System::JobObjects::*;
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        let ok = unsafe {
            QueryInformationJobObject(
                self.0,
                JobObjectExtendedLimitInformation,
                &mut info as *mut _ as *mut _,
                std::mem::size_of_val(&info) as u32,
                std::ptr::null_mut(),
            )
        };
        (ok != 0 && info.PeakJobMemoryUsed > 0).then_some(info.PeakJobMemoryUsed as u64)
    }
    pub(crate) fn limit_memory(&self, bytes: usize) -> Result<()> {
        use windows_sys::Win32::System::JobObjects::*;
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
            | JOB_OBJECT_LIMIT_PROCESS_MEMORY
            | JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
        info.BasicLimitInformation.ActiveProcessLimit = 4;
        info.ProcessMemoryLimit = bytes;
        if unsafe {
            SetInformationJobObject(
                self.0,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const _,
                std::mem::size_of_val(&info) as u32,
            )
        } == 0
        {
            return Err("image_worker_guard".into());
        }
        Ok(())
    }
    pub(crate) fn attach(child: &std::process::Child) -> Result<Self> {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::System::JobObjects::*;
        unsafe {
            let handle = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if handle.is_null() {
                return Err("image_worker_guard".into());
            }
            let guard = Self(handle);
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            if SetInformationJobObject(
                handle,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const _,
                std::mem::size_of_val(&info) as u32,
            ) == 0
                || AssignProcessToJobObject(handle, child.as_raw_handle() as _) == 0
            {
                return Err("image_worker_guard".into());
            }
            Ok(guard)
        }
    }
}
impl Drop for ProcessGroup {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.0);
        }
    }
}
fn sampling_progress(line: &str, steps: u32) -> Option<(u32, u32)> {
    if !line.contains("it/s") && !line.contains("s/it") {
        return None;
    }
    let fraction = line.rsplit('|').next()?.split_whitespace().next()?;
    let (step, total) = fraction.split_once('/')?;
    let step: u32 = step.parse().ok()?;
    let total = total.parse::<u32>().ok()?;
    (total > 0 && total <= steps && step <= total).then_some((step, total))
}
fn png_bytes(path: &Path, width: u32, height: u32) -> Result<Vec<u8>> {
    let file = read_locked(path)?;
    let size = file.metadata().map_err(|_| "image_output")?.len();
    if size > MAX_IMAGE {
        return Err("image_output".into());
    }
    let mut bytes = Vec::new();
    file.take(MAX_IMAGE + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "image_output")?;
    let decoder = png::Decoder::new(std::io::Cursor::new(&bytes));
    let mut reader = decoder.read_info().map_err(|_| "image_output")?;
    if reader.info().width != width
        || reader.info().height != height
        || reader.output_buffer_size() > 16 * 1024 * 1024
    {
        return Err("image_output".into());
    }
    let mut pixels = vec![0; reader.output_buffer_size()];
    reader.next_frame(&mut pixels).map_err(|_| "image_output")?;
    Ok(bytes)
}

fn native_video_input(path: &str, extensions: &[&str], error: &'static str) -> Result<PathBuf> {
    let requested = Path::new(path);
    model_library::no_links(requested).map_err(|_| error)?;
    let canonical = fs::canonicalize(requested).map_err(|_| error)?;
    model_library::no_links(&canonical).map_err(|_| error)?;
    let metadata = fs::metadata(&canonical).map_err(|_| error)?;
    let extension = canonical.extension().and_then(|value| value.to_str()).unwrap_or("");
    if !metadata.is_file() || !extensions.iter().any(|allowed| extension.eq_ignore_ascii_case(allowed)) {
        return Err(error.into());
    }
    Ok(canonical)
}

fn native_video_frames(directory: &Path, expected: u32) -> Result<Vec<String>> {
    let mut frames = Vec::new();
    for index in 0..expected {
        let path = directory.join(format!("frame_{index:03}.png"));
        if !path.is_file() {
            return Err("gif_vulkan_output".into());
        }
        frames.push(path.to_string_lossy().into_owned());
    }
    if directory.join(format!("frame_{expected:03}.png")).exists() {
        return Err("gif_vulkan_output".into());
    }
    Ok(frames)
}

/// Pin user-selected Wan LoRAs until generation ends, just like image inputs.
pub(crate) fn lock_video_loras(loras: &[ImageLora], cancel: &AtomicBool) -> Result<Vec<File>> {
    if loras.len() > 8 { return Err("image_lora".into()); }
    let mut files = Vec::with_capacity(loras.len());
    for lora in loras {
        if !lora.strength.is_finite() || !(-2.0..=2.0).contains(&lora.strength) {
            return Err("image_lora".into());
        }
        let path = Path::new(&lora.path);
        crate::privacy::check(path)?;
        if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("safetensors")) {
            return Err("image_lora_path".into());
        }
        let mut file = read_locked(path).map_err(|_| "image_lora_path")?;
        if file.metadata().map_err(|_| "image_lora_path")?.len() == 0 { return Err("image_lora_path".into()); }
        if let Some(expected) = &lora.sha256 {
            if sha(&mut file, Some(cancel), |_| {})? != *expected { return Err("image_lora_changed".into()); }
        }
        files.push(file);
    }
    Ok(files)
}

struct StagedLoras {
    directory: PathBuf,
    files: Vec<PathBuf>,
}
impl Drop for StagedLoras {
    fn drop(&mut self) {
        for file in self.files.iter().rev() {
            let _ = fs::remove_file(file);
        }
        let _ = fs::remove_dir(&self.directory);
    }
}

fn stage_native_loras(
    job_directory: &Path,
    loras: &[ImageLora],
    sources: &mut [File],
    cancel: &AtomicBool,
) -> Result<Option<StagedLoras>> {
    if loras.is_empty() {
        return Ok(None);
    }
    if loras.len() != sources.len() {
        return Err("image_lora_stage".into());
    }
    let directory = job_directory.join(format!("native-loras-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&directory).map_err(|_| "image_lora_stage")?;
    let mut staged = StagedLoras {
        directory,
        files: Vec::with_capacity(sources.len()),
    };
    for (index, source) in sources.iter_mut().enumerate() {
        source
            .seek(SeekFrom::Start(0))
            .map_err(|_| "image_lora_stage")?;
        let path = staged
            .directory
            .join(format!("local-studio-{}.safetensors", index + 1));
        let mut target = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|_| "image_lora_stage")?;
        staged.files.push(path);
        let mut buffer = vec![0; 1024 * 1024];
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("image_cancelled".into());
            }
            let read = source.read(&mut buffer).map_err(|_| "image_lora_stage")?;
            if read == 0 {
                break;
            }
            target
                .write_all(&buffer[..read])
                .map_err(|_| "image_lora_stage")?;
        }
        target.sync_all().map_err(|_| "image_lora_stage")?;
    }
    Ok(Some(staged))
}

fn native_lora_prompt(prompt: &str, loras: &[ImageLora]) -> String {
    let mut prompt = prompt.to_owned();
    if !loras.is_empty() {
        prompt.push('\n');
        for (index, lora) in loras.iter().enumerate() {
            prompt.push_str(&format!(
                "<lora:local-studio-{}:{}>",
                index + 1,
                lora.strength
            ));
        }
    }
    prompt
}

fn job_directory(job: &ImageJob, legacy: &Path) -> Result<PathBuf> {
    if uuid::Uuid::parse_str(&job.id)
        .map(|v| v.to_string())
        .ok()
        .as_deref()
        != Some(&job.id)
    {
        return Err("image_path".into());
    }
    let directory = job
        .working_directory
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| legacy.join(&job.id));
    if !directory.is_absolute()
        || directory.file_name().and_then(|n| n.to_str()) != Some(&job.id)
        || directory
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            != Some("image-results")
        || directory
            .components()
            .any(|c| c == std::path::Component::ParentDir)
    {
        return Err("image_path".into());
    }
    Ok(directory)
}

impl ImageEngine {
    pub fn new_with_comfy(
        config: &Path,
        runtime: PathBuf,
        comfy: Arc<crate::comfy::Comfy>,
    ) -> Result<Arc<Self>> {
        let outputs = config.join("image-results");
        fs::create_dir_all(&outputs).map_err(|_| "image_storage")?;
        let db = Connection::open(config.join("images.sqlite3")).map_err(|_| "image_storage")?;
        db.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE IF NOT EXISTS image_jobs(id TEXT PRIMARY KEY,json TEXT NOT NULL);").map_err(|_| "image_storage")?;
        let jobs = {
            let mut query = db.prepare("SELECT json FROM image_jobs ORDER BY json_extract(json, '$.createdAt') DESC, id DESC").map_err(|_| "image_storage")?;
            let rows = query
                .query_map([], |r| r.get::<_, String>(0))
                .map_err(|_| "image_storage")?;
            rows.map(|r| {
                r.map_err(|_| "image_storage".to_string()).and_then(|json| {
                    serde_json::from_str::<ImageJob>(&json).map_err(|_| "image_storage".into())
                })
            })
            .collect::<Result<Vec<_>>>()?
        };
        let (workspace, recovery_available) = workspace::load(&db, &jobs)?;
        let mut state = State {
            db,
            jobs,
            workspace,
            recovery_available,
            queue: Default::default(),
        };
        for job in &mut state.jobs {
            if job.status == "queued" {
                job.status = "paused".into();
                job.phase = "paused".into();
                job.error = Some("image_queue_paused".into());
            }
            if job.status == "running" {
                let output = job_directory(job, &outputs)
                    .ok()
                    .map(|p| p.join("image.png"));
                if let Some(output) =
                    output.filter(|p| png_bytes(p, job.request.width, job.request.height).is_ok())
                {
                    job.status = "completed".into();
                    job.phase = "completed".into();
                    job.output = Some(output.to_string_lossy().into());
                    job.step = job.sampling_steps.unwrap_or(job.request.steps);
                } else {
                    job.status = "interrupted".into();
                    job.phase = "interrupted".into();
                    job.error = Some("image_interrupted".into());
                }
            }
        }
        for job in &state.jobs {
            persist(&state, job)?;
        }
        Ok(Arc::new(Self {
            benchmarks: crate::benchmarks::Benchmarks::new(config)?,
            state: Mutex::new(state),
            active: Mutex::new(None),
            running: Mutex::new(None),
            config: outputs,
            runtime,
            comfy,
            stopped: AtomicBool::new(false),
        }))
    }
    #[cfg(test)]
    pub fn new(config: &Path, runtime: PathBuf) -> Result<Arc<Self>> {
        Self::new_with_comfy(
            config,
            runtime,
            crate::comfy::Comfy::new_with_checkpoints(config, None)?,
        )
    }
    pub fn list(&self) -> Result<Vec<ImageJob>> {
        let state = self.state.lock().map_err(|_| "image_storage")?;
        let mut jobs = state.jobs.clone();
        for job in &mut jobs {
            job.queue_position = state
                .queue
                .iter()
                .position(|p| p.id == job.id)
                .map(|index| index + 1);
        }
        Ok(jobs)
    }
    fn native_probe(&self, path: &str) -> ImageProbe {
        let mut result = ImageProbe {
            ready: false,
            family: None,
            model_bytes: None,
            missing: Vec::new(),
            runtime: "stable-diffusion.cpp cc515a0 · Vulkan".into(),
            device: None,
            vram_bytes: None,
            model_license: "unknown".into(),
            runtime_license: "MIT".into(),
        };
        if path.is_empty() {
            result.missing.push("image_model_missing".into());
        } else {
            match fs::canonicalize(path)
                .map_err(|_| "image_path".to_string())
                .and_then(|path| model_parts(&path))
            {
                Ok((bytes, missing)) => {
                    result.model_bytes = Some(bytes);
                    if missing.is_empty() {
                        result.family = Some("SDXL".into());
                    }
                    result.missing.extend(missing);
                }
                Err(error) => result.missing.push(error),
            }
        }
        let hardware = crate::hardware::discover();
        let mut vendors = Vec::new();
        for vendor in ["NVIDIA", "AMD", "Intel"] {
            if hardware.gpus.iter().any(|gpu| gpu.vendor == vendor) {
                vendors.push(vendor);
            }
        }
        match runtime_files(&self.runtime) {
            Ok(_locks) => match devices(&self.runtime, &vendors) {
                Ok(device) => result.device = Some(device),
                Err(error) => result.missing.push(error),
            },
            Err(error) => result.missing.push(error),
        }
        result.vram_bytes = result.device.as_ref().and_then(|device| {
            hardware
                .gpus
                .iter()
                .find(|gpu| device.to_ascii_lowercase().contains(&gpu.name.to_ascii_lowercase()))
                .and_then(|gpu| gpu.vram_bytes)
        });
        if result
            .vram_bytes
            .is_some_and(|bytes| bytes < 8 * 1024 * 1024 * 1024)
        {
            result.missing.push("image_vram".into());
        }
        result.ready = result.missing.is_empty();
        result
    }
    fn comfy_probe(&self, path: &str) -> ImageProbe {
        if !path.is_empty() {
            let canonical = fs::canonicalize(path).ok();
            if canonical.as_ref().is_some_and(|path| self.comfy.qwen_image21_path(path)) {
                let missing = self.comfy.qwen_image21_missing(canonical.as_deref().unwrap());
                let model = canonical.as_ref().and_then(|path| fs::metadata(path).ok()).map(|meta| meta.len());
                return ImageProbe {
                    ready: missing.is_empty(),
                    family: missing.is_empty().then_some("Qwen Image 2.1 GGUF".into()),
                    model_bytes: model,
                    missing,
                    runtime: "ComfyUI · Qwen Image 2.1 · lokale HTTP-API".into(),
                    device: Some("ComfyUI · 127.0.0.1".into()),
                    vram_bytes: crate::hardware::discover().gpus.iter().find(|g| g.vendor == "NVIDIA").and_then(|g| g.vram_bytes),
                    model_license: "unknown".into(), runtime_license: "GPL-3.0".into(),
                };
            }
            let checkpoint_ready = self.comfy.checkpoint(Path::new(path)).is_some();
            let model = fs::canonicalize(path)
                .ok()
                .and_then(|p| model_parts(&p).ok());
            let hardware = crate::hardware::discover();
            let mut missing = model
                .as_ref()
                .map(|(_, m)| m.clone())
                .unwrap_or_else(|| vec!["image_structure".into()]);
            if !checkpoint_ready {
                missing.push("comfy_checkpoint_unavailable".into());
            }
            return ImageProbe {
                ready: missing.is_empty(),
                family: missing.is_empty().then_some("SDXL".into()),
                model_bytes: model.map(|m| m.0),
                missing,
                runtime: "ComfyUI · lokale HTTP-API".into(),
                device: Some("ComfyUI · 127.0.0.1".into()),
                vram_bytes: hardware
                    .gpus
                    .iter()
                    .find(|g| g.vendor == "NVIDIA")
                    .and_then(|g| g.vram_bytes),
                model_license: "unknown".into(),
                runtime_license: "GPL-3.0".into(),
            };
        }
        ImageProbe {
            ready: false,
            family: None,
            model_bytes: None,
            missing: vec!["image_model_missing".into()],
            runtime: "ComfyUI · lokale HTTP-API".into(),
            device: Some("ComfyUI · 127.0.0.1".into()),
            vram_bytes: None,
            model_license: "unknown".into(),
            runtime_license: "GPL-3.0".into(),
        }
    }
    fn automatic_probe(&self, path: &str) -> ImageProbe {
        if self.comfy.qwen_image21_path(Path::new(path)) {
            return self.comfy_probe(path);
        }
        let hardware = crate::hardware::discover();
        let prefer_vulkan = !hardware.gpus.iter().any(|gpu| gpu.vendor == "NVIDIA")
            && hardware
                .gpus
                .iter()
                .any(|gpu| matches!(gpu.vendor.as_str(), "AMD" | "Intel"));
        if prefer_vulkan {
            let native = self.native_probe(path);
            if native.ready || !self.comfy.checkpoint_path(Path::new(path)) {
                return native;
            }
            let comfy = self.comfy_probe(path);
            return if comfy.ready { comfy } else { native };
        }
        let has_comfy_checkpoint = self.comfy.checkpoint_path(Path::new(path));
        if has_comfy_checkpoint {
            let comfy = self.comfy_probe(path);
            let has_nvidia = hardware.gpus.iter().any(|gpu| gpu.vendor == "NVIDIA");
            if keep_comfy_route_for_auto(has_nvidia, has_comfy_checkpoint, comfy.ready) {
                return comfy;
            }
        }
        self.native_probe(path)
    }
    pub fn probe(
        &self,
        path: &str,
        engine: ImageBackend,
        has_loras: bool,
        needs_native: bool,
    ) -> ImageProbe {
        if needs_native && engine == ImageBackend::Comfy {
            let mut probe = self.comfy_probe(path);
            probe.ready = false;
            probe.missing.push("comfy_reference".into());
            return probe;
        }
        let mut probe = match (engine, needs_native) {
            (_, true) | (ImageBackend::Vulkan, _) => self.native_probe(path),
            (ImageBackend::Comfy, _) => self.comfy_probe(path),
            (ImageBackend::Auto, _) => self.automatic_probe(path),
        };
        if has_loras && probe.family.as_deref() == Some("Qwen Image 2.1 GGUF") {
            probe.ready = false;
            probe.missing.push("comfy_qwen_lora".into());
        }
        probe
    }

    pub(crate) fn generate_vulkan_video(
        &self,
        request: NativeVideoRequest,
        directory: &Path,
    ) -> Result<Vec<String>> {
        self.generate_vulkan_video_cancellable(request, directory, &AtomicBool::new(false))
    }

    pub(crate) fn generate_vulkan_video_cancellable(
        &self,
        request: NativeVideoRequest,
        directory: &Path,
        cancel: &AtomicBool,
    ) -> Result<Vec<String>> {
        if request.prompt.len() > 8_000
            || request.negative_prompt.len() > 8_000
            || !(128..=2048).contains(&request.width)
            || !(128..=2048).contains(&request.height)
            || request.width % 16 != 0
            || request.height % 16 != 0
            || !(5..=81).contains(&request.frames)
            || (request.frames - 1) % 4 != 0
            || !(1..=50).contains(&request.steps)
            || !request.guidance.is_finite()
            || !(0.0..=20.0).contains(&request.guidance)
            || !(1..=50).contains(&request.fps)
        {
            return Err("gif_vulkan_parameters".into());
        }
        let source = request.source_path.as_deref().filter(|path| !path.trim().is_empty()).map(|path| -> Result<PathBuf> {
            let source = native_video_input(
                path,
                &["png", "jpg", "jpeg", "webp", "bmp"],
                "gif_ai_source",
            )?;
            if fs::metadata(&source).map_err(|_| "gif_ai_source")?.len() > 32 * 1024 * 1024 {
                return Err("gif_ai_source".into());
            }
            Ok(source)
        }).transpose()?;
        if source.is_none() && request.prompt.trim().is_empty() {
            return Err("gif_ai_prompt".into());
        }
        let model = native_video_input(
            &request.model_path,
            &["gguf", "safetensors"],
            "gif_vulkan_model",
        )?;
        let encoder = native_video_input(
            &request.encoder_path,
            &["gguf", "safetensors"],
            "gif_vulkan_encoder",
        )?;
        let vae = native_video_input(
            &request.vae_path,
            &["gguf", "safetensors"],
            "gif_vulkan_vae",
        )?;
        let model_name = model.file_name().and_then(|name| name.to_str()).unwrap_or("").to_ascii_lowercase();
        let channels=crate::comfy::wan_input_channels(&model);
        if source.is_some() && channels==Some(16) {return Err("gif_ai_model_t2v".into());}
        if source.is_none() && channels==Some(36) {return Err("gif_ai_model_i2v".into());}
        if (model_name.contains("wan2.2") || model_name.contains("wan_2.2") || model_name.contains("wan2_2")) && !model_name.contains("ti2v") {return Err("gif_ai_model_split".into());}
        if source.is_some()
            && (model_name.contains("_t2v") || model_name.contains("-t2v"))
            && !model_name.contains("ti2v")
        {
            return Err("gif_vulkan_model".into());
        }
        if source.is_none()
            && (model_name.contains("_i2v") || model_name.contains("-i2v"))
            && !model_name.contains("ti2v")
        {
            return Err("gif_vulkan_model_i2v".into());
        }
        model_library::no_links(directory).map_err(|_| "gif_storage")?;
        let directory = fs::canonicalize(directory).map_err(|_| "gif_storage")?;
        let _directory_guards = crate::gallery::directory_guards(&directory)?;
        let _runtime_locks = runtime_files(&self.runtime)?;
        let mut input_locks = Vec::with_capacity(4);
        if let Some(source) = source.as_ref() {
            input_locks.push(read_locked(source).map_err(|_| "gif_ai_source")?);
        }
        input_locks.push(read_locked(&model).map_err(|_| "gif_vulkan_model")?);
        input_locks.push(read_locked(&encoder).map_err(|_| "gif_vulkan_encoder")?);
        input_locks.push(read_locked(&vae).map_err(|_| "gif_vulkan_vae")?);
        let _input_locks = input_locks;
        let mut lora_locks = lock_video_loras(&request.loras, cancel)?;
        let staged_loras = stage_native_loras(&directory, &request.loras, &mut lora_locks, cancel)?;
        let hardware = crate::hardware::discover();
        let mut vendors = Vec::new();
        for vendor in ["NVIDIA", "AMD", "Intel"] {
            if hardware.gpus.iter().any(|gpu| gpu.vendor == vendor) {
                vendors.push(vendor);
            }
        }
        let device = devices(&self.runtime, &vendors)?;
        let backend = device.split('\t').next().ok_or("image_gpu")?;
        let backend_assignment = format!("diffusion={backend},vae=cpu");
        let task_id = uuid::Uuid::new_v4().to_string();
        let _admission = crate::resources::shared()
            .acquire_unmeasured(&task_id, "gif", true, &cancel)
            .map_err(|error| if error == "resource_cancelled" { "gif_vulkan_cancelled".into() } else { error })?;
        let prompt = directory.join("prompt.txt");
        let negative = directory.join("negative.txt");
        fs::write(&prompt, native_lora_prompt(&request.prompt, &request.loras)).map_err(|_| "gif_storage")?;
        fs::write(&negative, request.negative_prompt).map_err(|_| "gif_storage")?;
        let output = directory.join("frame_%03d.png");
        let log_path = directory.join("runtime.log");
        let log = File::options().write(true).create_new(true).open(&log_path).map_err(|_| "gif_storage")?;
        let stderr = log.try_clone().map_err(|_| "gif_storage")?;
        let mut cmd = command(&self.runtime);
        if let Some(staged) = &staged_loras {
            cmd.arg("--lora-model-dir").arg(&staged.directory).args(["--lora-apply-mode", "auto"]);
        }
        cmd.args(["-M", "vid_gen", "--diffusion-model"])
            .arg(&model)
            .arg("--t5xxl")
            .arg(&encoder)
            .arg("--vae")
            .arg(&vae);
        if let Some(source) = source.as_ref() {
            cmd.arg("--init-img").arg(source);
        }
        cmd.arg("--prompt-file")
            .arg(&prompt)
            .arg("--negative-prompt-file")
            .arg(&negative)
            .args([
                "-W",
                &request.width.to_string(),
                "-H",
                &request.height.to_string(),
                "--steps",
                &request.steps.to_string(),
                "--cfg-scale",
                &request.guidance.to_string(),
                "--seed",
                &request.seed.to_string(),
                "--video-frames",
                &request.frames.to_string(),
                "--fps",
                &request.fps.to_string(),
                "--sampling-method",
                "euler",
                "--rng",
                "cpu",
                "--backend",
                &backend_assignment,
                "--auto-fit",
                "on",
                "--diffusion-fa",
                "--offload-to-cpu",
                "--vae-tiling",
                "--temporal-tiling",
                "--vae-format",
                "wan",
                "-o",
            ])
            .arg(&output)
            .stdout(Stdio::from(log))
            .stderr(Stdio::from(stderr));
        let mut child = cmd.spawn().map_err(|_| "image_runtime_start")?;
        let _group = match ProcessGroup::attach(&child) {
            Ok(group) => group,
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
        };
        let status = loop {
            if cancel.load(Ordering::SeqCst) {
                let _ = child.kill();
                let _ = child.wait();
                return Err("video_generation_cancelled".into());
            }
            if let Some(status) = child.try_wait().map_err(|_| "image_runtime_start")? {
                break status;
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        let frames = native_video_frames(&directory, request.frames);
        let mut log_text = String::new();
        let _ = File::open(log_path).and_then(|file| file.take(4 * 1024 * 1024).read_to_string(&mut log_text));
        let lower = log_text.to_ascii_lowercase();
        if source.is_some()
            && (lower.contains("wan2.x-t2v-") || lower.contains("wan2.1-t2v-") || lower.contains("wan2.2-t2v-"))
            && !lower.contains("ti2v")
        {
            return Err("gif_vulkan_model".into());
        }
        if status.success() && frames.is_ok() {
            return frames;
        }
        if lower.contains("out of memory") || lower.contains("cannot make enough memory available") || lower.contains("workspace capacity") {
            return Err("gif_vulkan_memory".into());
        }
        frames.map_err(|_| "gif_vulkan_execution".into())
    }
    fn update(&self, id: &str, save: bool, change: impl FnOnce(&mut ImageJob)) -> Result<()> {
        let mut state = self.state.lock().map_err(|_| "image_storage")?;
        let index = state
            .jobs
            .iter()
            .position(|j| j.id == id)
            .ok_or("image_missing")?;
        if save {
            let mut job = state.jobs[index].clone();
            change(&mut job);
            persist(&state, &job)?;
            state.jobs[index] = job;
        } else {
            change(&mut state.jobs[index]);
        }
        Ok(())
    }
    fn execute(
        &self,
        job: ImageJob,
        directory: PathBuf,
        cancel: Arc<AtomicBool>,
        _model_pin: File,
        mut extension_pins: Vec<File>,
    ) -> Result<()> {
        let mut started = Instant::now();
        let mut peak_memory = None;
        let result = (|| -> Result<String> {
            self.update(&job.id, true, |j| j.phase = "waiting".into())?;
            let resources = crate::resources::shared();
            let shared_graphics_memory = !job.runtime.starts_with("ComfyUI")
                && (job.device.to_ascii_uppercase().contains("AMD")
                    || job.device.to_ascii_uppercase().contains("INTEL"));
            let _admission = if job.runtime.starts_with("ComfyUI") || shared_graphics_memory {
                resources.acquire_unmeasured(&job.id, "image", true, &cancel)
            } else {
                resources.acquire(
                    &job.id,
                    "image",
                    admission_ram(job.model_bytes),
                    true,
                    &cancel,
                )
            }
            .map_err(|e| {
                if e == "resource_cancelled" {
                    "image_cancelled".to_string()
                } else {
                    e
                }
            })?;
            started = Instant::now();
            let _directory_pins = crate::gallery::directory_guards(&directory)?;
            let mut model = read_locked(Path::new(&job.request.model_path))?;
            if !self.comfy.qwen_image21_path(Path::new(&job.request.model_path))
                && model_parts(Path::new(&job.request.model_path))?.1.len() != 0 {
                return Err("image_structure".into());
            }
            let mut reported = Instant::now();
            let digest = sha(&mut model, Some(&cancel), |bytes| {
                if reported.elapsed() > Duration::from_millis(200) {
                    let _ = self.update(&job.id, false, |j| j.hashed_bytes = bytes);
                    reported = Instant::now();
                }
            })?;
            if job
                .model_sha256
                .as_deref()
                .is_some_and(|expected| expected != digest)
            {
                return Err("image_model_changed".into());
            }
            self.update(&job.id, true, |j| {
                j.model_sha256 = Some(digest);
                j.hashed_bytes = j.model_bytes;
                j.phase = "loading".into();
            })?;
            fs::write(directory.join("prompt.txt"), &job.request.prompt)
                .map_err(|_| "image_storage")?;
            fs::write(directory.join("negative.txt"), &job.request.negative_prompt)
                .map_err(|_| "image_storage")?;
            let output = directory.join("image.png");
            let request = &job.request;
            if job.runtime.starts_with("ComfyUI") {
                if request.reference.is_some() {
                    return Err("comfy_reference".into());
                }
                self.comfy.generate(
                    request,
                    &output,
                    &cancel,
                    |phase| {
                        let _ = self.update(&job.id, false, |j| {
                            j.phase = phase.into();
                            j.elapsed_ms = started.elapsed().as_millis() as u64;
                        });
                    },
                    |detail| {
                        let _ = self.update(&job.id, false, |j| {
                            j.log_tail.push_str(detail);
                            j.log_tail.push('\n');
                            if j.log_tail.len() > 64 * 1024 {
                                let mut keep = j.log_tail.len() - 48 * 1024;
                                while !j.log_tail.is_char_boundary(keep) {
                                    keep += 1;
                                }
                                j.log_tail.drain(..keep);
                            }
                        });
                    },
                )?;
                png_bytes(&output, request.width, request.height)?;
                return Ok(output.to_string_lossy().into());
            }
            let _runtime_locks = runtime_files(&self.runtime)?;
            let backend = job.device.split('\t').next().ok_or("image_gpu")?;
            let mut cmd = command(&self.runtime);
            let _reference_pins = reference::run_inputs(request, &directory, &mut cmd)?;
            let staged_loras =
                stage_native_loras(&directory, &request.loras, &mut extension_pins, &cancel)?;
            let runtime_prompt = if staged_loras.is_some() {
                let path = directory.join("runtime-prompt.txt");
                fs::write(&path, native_lora_prompt(&request.prompt, &request.loras)).map_err(|_| "image_storage")?;
                path
            } else {
                directory.join("prompt.txt")
            };
            cmd.args(["-m", &request.model_path, "--prompt-file"])
                .arg(runtime_prompt)
                .arg("--negative-prompt-file")
                .arg(directory.join("negative.txt"))
                .args([
                    "-W",
                    &request.width.to_string(),
                    "-H",
                    &request.height.to_string(),
                    "--steps",
                    &request.steps.to_string(),
                    "--cfg-scale",
                    &request.guidance.to_string(),
                    "--seed",
                    &request.seed.to_string(),
                    "--sampling-method",
                    &request.sampler,
                    "--scheduler",
                    "karras",
                    "--rng",
                    "cpu",
                    "--backend",
                    backend,
                    "--auto-fit",
                    if shared_graphics_memory { "on" } else { "off" },
                    "--diffusion-fa",
                    "-o",
                ])
                .arg(&output)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            if let Some(staged) = &staged_loras {
                cmd.arg("--lora-model-dir")
                    .arg(&staged.directory)
                    .args(["--lora-apply-mode", "auto"]);
            }
            if cancel.load(Ordering::Relaxed) {
                return Err("image_cancelled".into());
            }
            if request.vae_on_cpu {
                cmd.arg("--vae-on-cpu");
            }
            let mut child = cmd.spawn().map_err(|_| "image_runtime_start")?;
            let _group = match ProcessGroup::attach(&child) {
                Ok(group) => group,
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(error);
                }
            };
            let (sender, receiver) = std::sync::mpsc::sync_channel::<String>(256);
            let mut readers = Vec::new();
            let streams: Vec<Box<dyn Read + Send>> = vec![
                Box::new(child.stdout.take().unwrap()),
                Box::new(child.stderr.take().unwrap()),
            ];
            for mut stream in streams {
                let sender = sender.clone();
                readers.push(std::thread::spawn(move || {
                    let mut pending = Vec::new();
                    let mut data = [0; 4096];
                    while let Ok(n) = stream.read(&mut data) {
                        if n == 0 {
                            break;
                        }
                        for byte in &data[..n] {
                            if *byte == b'\n' || *byte == b'\r' {
                                if !pending.is_empty() {
                                    let _ =
                                        sender.try_send(String::from_utf8_lossy(&pending).into());
                                    pending.clear();
                                }
                            } else if pending.len() < 8192 {
                                pending.push(*byte);
                            }
                        }
                    }
                    if !pending.is_empty() {
                        let _ = sender.try_send(String::from_utf8_lossy(&pending).into());
                    }
                }));
            }
            drop(sender);
            let mut terminal = None;
            let mut memory_error = false;
            let status = loop {
                for line in receiver.try_iter() {
                    if line.contains("out of memory")
                        || line.contains("cannot make enough memory available")
                    {
                        memory_error = true;
                    }
                    let _ = self.update(&job.id, false, |j| {
                        if line.contains("generating image:") {
                            j.phase = "sampling".into();
                        }
                        if line.contains("decoding") && line.contains("latents") {
                            j.phase = "decoding".into();
                        }
                        if let Some((step, total)) = sampling_progress(&line, request.steps) {
                            j.phase = "sampling".into();
                            j.step = step;
                            j.sampling_steps = Some(total);
                        }
                        j.log_tail.push_str(&line);
                        j.log_tail.push('\n');
                        if j.log_tail.len() > 64 * 1024 {
                            let mut keep = j.log_tail.len() - 48 * 1024;
                            while !j.log_tail.is_char_boundary(keep) {
                                keep += 1;
                            }
                            j.log_tail.drain(..keep);
                        }
                        j.elapsed_ms = started.elapsed().as_millis() as u64;
                    });
                }
                if cancel.load(Ordering::Relaxed) {
                    terminal = Some("image_cancelled");
                    let _ = child.kill();
                }
                match child.try_wait() {
                    Ok(Some(status)) => break status,
                    Ok(None) => {}
                    Err(_) => {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err("image_runtime_start".into());
                    }
                }
                std::thread::sleep(Duration::from_millis(40));
            };
            for reader in readers {
                let _ = reader.join();
            }
            peak_memory = _group.peak_memory();
            if let Some(error) = terminal {
                return Err(error.into());
            }
            if cancel.load(Ordering::Relaxed) {
                return Err("image_cancelled".into());
            }
            if !status.success() {
                if png_bytes(&output, request.width, request.height).is_err() {
                    return Err(if memory_error {
                        "image_memory"
                    } else {
                        "image_execution"
                    }
                    .into());
                }
                let _=self.update(&job.id,false,|j|j.log_tail.push_str("\nLocal Studio: Runtime meldete nach einer vollständig geschriebenen, gültigen PNG-Ausgabe einen Fehler; Ergebnis wurde erhalten.\n"));
            }
            png_bytes(&output, request.width, request.height)?;
            reference::compose(request, &directory, &output)?;
            Ok(output.to_string_lossy().into())
        })();
        self.update(&job.id, true, |j| {
            j.elapsed_ms = started.elapsed().as_millis() as u64;
            j.finished_at = Some(crate::database::now());
            match result {
                Ok(output) => {
                    j.status = "completed".into();
                    j.phase = "completed".into();
                    j.step = j.sampling_steps.unwrap_or(j.request.steps);
                    j.output = Some(output);
                }
                Err(error) => {
                    j.status = if error == "image_cancelled" {
                        "cancelled"
                    } else {
                        "failed"
                    }
                    .into();
                    j.phase = j.status.clone();
                    j.error = Some(error);
                }
            }
        })?;
        if let Some(measured) = self
            .list()?
            .into_iter()
            .find(|j| j.id == job.id && j.status == "completed")
        {
            if let Err(error) = self.benchmarks.image(&measured, peak_memory) {
                let _ = self.update(&job.id, true, |j| {
                    j.log_tail.push_str("\n");
                    j.log_tail.push_str(&error);
                });
            }
        }
        if let Ok(jobs) = self.list() {
            if let Some(job) = jobs.iter().find(|j| j.id == job.id) {
                if let Ok(json) = serde_json::to_vec_pretty(job) {
                    let _ = fs::write(directory.join("metadata.json"), json);
                }
            }
        }
        Ok(())
    }
    pub fn shutdown(&self) {
        self.stop();
        let active = self.active.lock().ok().and_then(|mut a| a.take());
        if let Some(a) = active {
            let _ = a.thread.join();
        }
    }
    fn output(&self, id: &str) -> Result<String> {
        let job = self
            .list()?
            .into_iter()
            .find(|j| j.id == id && j.status == "completed" && !j.discarded)
            .ok_or("image_missing")?;
        let output = job
            .saved_path
            .clone()
            .or(job.output.clone())
            .ok_or("image_missing")?;
        let path = Path::new(&output);
        if job.saved_path.is_none() && path != job_directory(&job, &self.config)?.join("image.png")
        {
            return Err("image_path".into());
        }
        let bytes = png_bytes(path, job.request.width, job.request.height)?;
        Ok(format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(bytes)
        ))
    }
    pub(crate) fn project_source(&self, id: &str) -> Result<(PathBuf, File, Vec<File>)> {
        let s = self.state.lock().map_err(|_| "image_storage")?;
        let job = s
            .jobs
            .iter()
            .find(|j| j.id == id && j.status == "completed" && !j.discarded)
            .ok_or("image_missing")?;
        let path = PathBuf::from(
            job.saved_path
                .as_ref()
                .or(job.output.as_ref())
                .ok_or("image_missing")?,
        );
        if job.saved_path.is_none() && path != job_directory(job, &self.config)?.join("image.png") {
            return Err("image_path".into());
        }
        let pins = crate::gallery::directory_guards(path.parent().ok_or("image_path")?)?;
        let file = crate::gallery::lock_file(&path)?;
        if job.saved_path.is_some()
            && job.saved_binding.as_deref() != Some(&crate::gallery::saved_binding(&path)?)
        {
            return Err("image_missing".into());
        }
        png_bytes(&path, job.request.width, job.request.height)?;
        Ok((path, file, pins))
    }
    pub(crate) fn clear_gallery_duplicate(&self, id: &str) -> Result<()> {
        let state = self.state.lock().map_err(|_| "image_storage")?;
        let job = state
            .jobs
            .iter()
            .find(|j| j.id == id)
            .ok_or("image_missing")?;
        if uuid::Uuid::parse_str(&job.id).is_err() {
            return Err("image_path".into());
        }
        let owned = job_directory(&job, &self.config)?.join("image.png");
        if let Some(output) = &job.output {
            if Path::new(output) != owned {
                return Err("image_path".into());
            }
            if owned.exists() {
                crate::gallery::delete_owned(&owned)?;
            }
        }
        Ok(())
    }
    pub(crate) fn relocate_gallery(&self, id: &str, from: &Path, to: Option<&Path>) -> Result<()> {
        let mut state = self.state.lock().map_err(|_| "image_storage")?;
        let mut job = state
            .jobs
            .iter()
            .find(|j| j.id == id)
            .cloned()
            .ok_or("image_missing")?;
        let normalized = |p: &Path| {
            p.to_string_lossy()
                .trim_start_matches(r"\\?\")
                .replace('/', "\\")
                .to_lowercase()
        };
        if to.is_none() && job.discarded && job.saved_path.is_none() {
            return Ok(());
        }
        if to.is_some_and(|p| {
            job.saved_path
                .as_ref()
                .is_some_and(|s| normalized(Path::new(s)) == normalized(p))
        }) {
            return Ok(());
        }
        if !job
            .saved_path
            .as_ref()
            .is_some_and(|s| normalized(Path::new(s)) == normalized(from))
        {
            return Err("gallery_changed".into());
        }
        if let Some(to) = to {
            job.saved_path = Some(to.to_string_lossy().into());
        } else {
            if uuid::Uuid::parse_str(&job.id).is_err() {
                return Err("image_path".into());
            }
            let owned = job_directory(&job, &self.config)?.join("image.png");
            if let Some(output) = &job.output {
                if normalized(Path::new(output)) != normalized(&owned) {
                    return Err("image_path".into());
                }
                if owned.exists() {
                    crate::gallery::delete_owned(&owned)?;
                }
            }
            job.saved_path = None;
            job.output = None;
            job.discarded = true;
        }
        persist(&state, &job)?;
        if let Some(current) = state.jobs.iter_mut().find(|j| j.id == id) {
            *current = job;
        }
        Ok(())
    }
    fn save(&self, id: &str, gallery: &Path) -> Result<String> {
        let mut state = self.state.lock().map_err(|_| "image_storage")?;
        let mut job = state
            .jobs
            .iter()
            .find(|j| j.id == id && j.status == "completed" && !j.discarded)
            .cloned()
            .ok_or("image_missing")?;
        if let Some(saved) = &job.saved_path {
            return Ok(saved.clone());
        }
        model_library::no_links(gallery).map_err(|_| "image_path")?;
        let output = job.output.as_ref().ok_or("image_missing")?;
        if Path::new(output) != job_directory(&job, &self.config)?.join("image.png") {
            return Err("image_path".into());
        }
        let bytes = png_bytes(Path::new(output), job.request.width, job.request.height)?;
        // Keep generated media in the selected gallery folder.  A UUID in the
        // filename prevents collisions without creating a directory per image.
        let image = gallery.join(format!("Local-Studio-{}.png", uuid::Uuid::new_v4()));
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&image)
            .map_err(|_| "image_storage")?;
        file.write_all(&bytes).map_err(|_| "image_storage")?;
        file.sync_all().map_err(|_| "image_storage")?;
        drop(file);
        if job.restricted {
            crate::privacy::mark(&image)?;
        }
        job.saved_binding = Some(crate::gallery::saved_binding(&image)?);
        job.saved_path = Some(image.to_string_lossy().into());
        persist(&state, &job)?;
        if let Some(existing) = state.jobs.iter_mut().find(|j| j.id == id) {
            *existing = job.clone();
        }
        Ok(job.saved_path.unwrap())
    }
}
#[tauri::command]
pub async fn image_probe(
    path: String,
    backend: ImageBackend,
    has_loras: bool,
    needs_native: bool,
    has_ip_adapter: Option<bool>,
    state: tauri::State<'_, Arc<ImageEngine>>,
) -> Result<ImageProbe> {
    let privacy_epoch = crate::privacy::epoch();
    let privacy_result = (async {
        let image_engine = state.inner().clone();
        tauri::async_runtime::spawn_blocking(move || {
            let mut probe = image_engine.probe(&path, if has_ip_adapter == Some(true) { ImageBackend::Comfy } else { backend }, has_loras, needs_native);
            if has_ip_adapter == Some(true) {
                probe.missing.extend(image_engine.comfy.ip_adapter_missing());
                if probe.family.as_deref() != Some("SDXL") || backend == ImageBackend::Vulkan || needs_native { probe.missing.push("image_ip_adapter_backend".into()); }
                probe.ready = probe.missing.is_empty();
            }
            probe
        })
            .await
            .map_err(|_| "image_storage".into())
    })
    .await;
    crate::privacy::finish(privacy_epoch, privacy_result)
}
#[tauri::command]
pub fn image_jobs(state: tauri::State<'_, Arc<ImageEngine>>) -> Result<Vec<ImageJob>> {
    let privacy_epoch = crate::privacy::epoch();
    let privacy_result = (|| {
        let mut jobs = state.list()?;
        if crate::privacy::locked() {
            for j in &mut jobs {
                if j.restricted || crate::privacy::request(&j.request) {
                    j.locked = true;
                    crate::privacy::redact(&mut j.request);
                    j.output = None;
                    j.saved_path = None;
                    j.saved_binding = None;
                    j.working_directory = None;
                    j.log_tail.clear();
                    j.error = None;
                }
            }
        }
        Ok(jobs)
    })();
    crate::privacy::finish(privacy_epoch, privacy_result)
}
#[tauri::command]
pub async fn image_generate(
    request: ImageRequest,
    core: tauri::State<'_, Arc<Core>>,
    state: tauri::State<'_, Arc<ImageEngine>>,
) -> Result<ImageJob> {
    let privacy_epoch = crate::privacy::epoch();
    let privacy_result = (async {
        let temporary = core.storage_paths()?.temporary;
        let engine = state.inner().clone();
        tauri::async_runtime::spawn_blocking(move || {
            engine.start_in(request, Some(Path::new(&temporary)))
        })
        .await
        .map_err(|_| "image_storage")?
    })
    .await;
    crate::privacy::finish(privacy_epoch, privacy_result)
}
#[tauri::command]
pub fn image_cancel(id: String, state: tauri::State<'_, Arc<ImageEngine>>) -> Result<()> {
    state.cancel(&id)
}
#[tauri::command]
pub async fn image_output(id: String, state: tauri::State<'_, Arc<ImageEngine>>) -> Result<String> {
    let privacy_epoch = crate::privacy::epoch();
    let privacy_result = (async {
        let engine = state.inner().clone();
        tauri::async_runtime::spawn_blocking(move || engine.output(&id))
            .await
            .map_err(|_| "image_storage")?
    })
    .await;
    crate::privacy::finish(privacy_epoch, privacy_result)
}
#[tauri::command]
pub async fn image_save(
    id: String,
    folder: Option<String>,
    core: tauri::State<'_, Arc<Core>>,
    state: tauri::State<'_, Arc<ImageEngine>>,
) -> Result<String> {
    let privacy_epoch = crate::privacy::epoch();
    let privacy_result = (async {
        // `gallery::resolve` compares canonical paths. Use the same canonical
        // root as every other gallery command so the empty-folder fallback is
        // accepted on Windows too.
        let root = crate::gallery::root(&core)?;
        let gallery = crate::gallery::resolve(&root, folder.as_deref().unwrap_or(""))?;
        if !gallery.is_dir() {
            return Err("gallery_path".into());
        }
        let engine = state.inner().clone();
        tauri::async_runtime::spawn_blocking(move || engine.save(&id, &gallery))
            .await
            .map_err(|_| "image_storage")?
    })
    .await;
    crate::privacy::finish(privacy_epoch, privacy_result)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    #[test]
    fn custom_dimensions_obey_grid_area_and_integer_limits() {
        for (w, h) in [
            (640, 960),
            (768, 1152),
            (1344, 768),
            (2048, 1024),
            (2048, 2048),
            (4096, 1024),
            (1920, 1088),
        ] {
            assert!(valid_dimensions(w, h));
        }
        for (w, h) in [
            (2048, 2112),
            (4096, 4096),
            (4160, 512),
            (0, 512),
            (641, 960),
            (1920, 1080),
            (u32::MAX, u32::MAX),
        ] {
            assert!(!valid_dimensions(w, h));
        }
    }
    #[test]
    fn four_megapixel_rgba_output_fits_decode_budget() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("large.png");
        let mut data = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut data, 2048, 2048);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder
                .write_header()
                .unwrap()
                .write_image_data(&vec![128; 2048 * 2048 * 4])
                .unwrap();
        }
        fs::write(&path, &data).unwrap();
        assert_eq!(png_bytes(&path, 2048, 2048).unwrap(), data);
        assert!(png_bytes(&path, 2048, 1024).is_err());
    }
    pub(crate) fn request() -> ImageRequest {
        ImageRequest {
            conditioning: vec![],
            ip_adapter: None,
            engine: ImageBackend::Auto,
            vae_on_cpu: false,
            reference: None,
            loras: vec![],
            model_path: "model".into(),
            prompt: "test".into(),
            negative_prompt: String::new(),
            width: 512,
            height: 512,
            steps: 20,
            guidance: 5.,
            seed: 42,
            sampler: "euler".into(),
        }
    }
    #[test]
    fn rejects_invalid_or_unbounded_parameters() {
        let mut r = request();
        assert!(validate(&r).is_ok());
        r.width = 4160;
        assert!(validate(&r).is_err());
        r.width = 512;
        r.guidance = f32::NAN;
        assert!(validate(&r).is_err());
        r.guidance = 5.;
        r.sampler = "--rpc-servers".into();
        assert!(validate(&r).is_err());
    }
    #[test]
    fn progress_uses_denoiser_steps_not_weight_loading() {
        assert_eq!(
            sampling_progress("|====>| 2/20 - 3.71it/s", 20),
            Some((2, 20))
        );
        assert_eq!(sampling_progress("|####| 20/20 - 2.00GB/s", 20), None);
        assert_eq!(sampling_progress("|====>| 2/40 - 1.2s/it", 20), None);
        assert_eq!(sampling_progress("|====>| 3/5 - 1.2s/it", 6), Some((3, 5)));
    }
    #[test]
    fn missing_runtime_never_claims_ready() {
        let dir = tempfile::tempdir().unwrap();
        assert!(runtime_files(dir.path()).is_err());
    }
    #[test]
    fn native_admission_includes_checkpoint_size_and_working_memory() {
        let model = 7 * 1024 * 1024 * 1024;
        assert_eq!(admission_ram(model), 8 * 1024 * 1024 * 1024);
    }
    #[test]
    fn auto_does_not_switch_nvidia_comfy_checkpoints_to_vulkan_during_api_hiccup() {
        assert!(keep_comfy_route_for_auto(true, true, false));
        assert!(keep_comfy_route_for_auto(true, true, true));
        assert!(!keep_comfy_route_for_auto(true, false, false));
        assert!(!keep_comfy_route_for_auto(false, true, false));
        assert!(keep_comfy_route_for_auto(false, true, true));
    }
    #[test]
    fn vulkan_device_selection_accepts_amd_intel_and_prefers_detected_vendor_order() {
        let output = "Vulkan0\tAMD Radeon(TM) Graphics\nVulkan1\tNVIDIA GeForce RTX 4080\nCPU\tProcessor\n";
        assert_eq!(
            select_vulkan_device(output, &["NVIDIA", "AMD"]).as_deref(),
            Some("Vulkan1\tNVIDIA GeForce RTX 4080")
        );
        assert_eq!(
            select_vulkan_device(output, &["AMD"]).as_deref(),
            Some("Vulkan0\tAMD Radeon(TM) Graphics")
        );
        assert_eq!(
            select_vulkan_device("Vulkan0\tIntel Arc Graphics\n", &["Intel"]).as_deref(),
            Some("Vulkan0\tIntel Arc Graphics")
        );
        assert!(select_vulkan_device("CPU\tProcessor\n", &["AMD"]).is_none());
    }
    #[test]
    fn legacy_image_requests_default_to_automatic_engine_selection() {
        let value = serde_json::to_value(request()).unwrap();
        let mut legacy = value.as_object().unwrap().clone();
        legacy.remove("engine");
        let decoded: ImageRequest = serde_json::from_value(legacy.into()).unwrap();
        assert_eq!(decoded.engine, ImageBackend::Auto);
    }
    #[test]
    fn video_loras_reject_invalid_inputs_and_pin_selected_files() {
        let dir=tempfile::tempdir().unwrap();
        let path=dir.path().join("motion.safetensors");
        fs::write(&path,b"local model data").unwrap();
        let lora=ImageLora{path:path.to_string_lossy().into(),strength:0.75,sha256:None};
        let cancel=AtomicBool::new(false);
        let pins=lock_video_loras(&[lora.clone()],&cancel).unwrap();
        assert!(OpenOptions::new().write(true).open(&path).is_err());
        drop(pins);
        assert!(lock_video_loras(&[ImageLora{strength:f32::NAN,..lora.clone()}],&cancel).is_err());
        assert!(lock_video_loras(&vec![lora.clone();9],&cancel).is_err());
        assert!(lock_video_loras(&[ImageLora{path:"not-a-model.py".into(),..lora.clone()}],&cancel).is_err());
        assert!(lock_video_loras(&[ImageLora{sha256:Some("wrong".into()),..lora}],&cancel).is_err());
    }

    #[test]
    fn native_loras_are_staged_with_neutral_names_and_cleaned_up() {
        let directory = tempfile::tempdir().unwrap();
        let source_path = directory.path().join("user-name.safetensors");
        fs::write(&source_path, b"checked lora bytes").unwrap();
        let mut request = request();
        request.prompt = "portrait".into();
        request.loras = vec![ImageLora {
            path: source_path.to_string_lossy().into(),
            strength: 0.75,
            sha256: None,
        }];
        let mut sources = vec![File::open(&source_path).unwrap()];
        let staged = stage_native_loras(
            directory.path(),
            &request.loras,
            &mut sources,
            &AtomicBool::new(false),
        )
            .unwrap()
            .unwrap();
        let staged_directory = staged.directory.clone();
        assert_eq!(
            fs::read(staged.directory.join("local-studio-1.safetensors")).unwrap(),
            b"checked lora bytes"
        );
        assert_eq!(
            native_lora_prompt(&request.prompt, &request.loras),
            "portrait\n<lora:local-studio-1:0.75>"
        );
        drop(staged);
        assert!(!staged_directory.exists());
    }
}

#[cfg(test)]
#[path = "image_engine_tests.rs"]
mod lifecycle_tests;
