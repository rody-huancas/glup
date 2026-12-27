use std::path::PathBuf;

use tauri::{
    ipc::{InvokeBody, Request},
    AppHandle, Manager,
};

use crate::services::{
    actions::{self, ActionReport, ActionRequest, FinishPageImagesRequest, OrganizeRequest, PageImagesRequest, PasswordCheckRequest, SignRequest},
    pdf::save_images::{self, PageImageSessions, SavePageParams, PAGE_ERROR},
    task_files::TaskFiles,
    tasks::{self, TaskRecord},
};

const SESSION_HEADER: &str = "x-glup-session";
const PAGE_HEADER: &str    = "x-glup-page";

// Heavy image work runs on a blocking worker, so the island never freezes.
// The task is registered before it starts and its result stored when it ends, so it completes and stays
// available (get_active_tasks) even if nobody is waiting for this call anymore.
#[tauri::command]
pub async fn run_action(app: AppHandle, request: ActionRequest) -> Result<ActionReport, String> {
    let task = request.task_id.clone();

    if let Some(task) = &task {
        tasks::start(&app, task, &request.action_id);
    }

    let worker = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || actions::run(&worker, request))
        .await
        .map_err(|error| error.to_string())
        .and_then(|result| result);

    if let Some(task) = &task {
        tasks::finish(&app, task, &result);
    }

    result
}

// "Firmar" runs like any other action: registered task, blocking worker, result kept.
#[tauri::command]
pub async fn sign_pdf(app: AppHandle, request: SignRequest) -> Result<ActionReport, String> {
    let task = request.task_id.clone();

    if let Some(task) = &task {
        tasks::start(&app, task, "sign");
    }

    let worker = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || actions::sign_pdf(&worker, request))
        .await
        .map_err(|error| error.to_string())
        .and_then(|result| result);

    if let Some(task) = &task {
        tasks::finish(&app, task, &result);
    }

    result
}

// "Organizar páginas", like "Firmar": registered task, blocking worker, result kept.
#[tauri::command]
pub async fn organize_pdf(app: AppHandle, request: OrganizeRequest) -> Result<ActionReport, String> {
    let task = request.task_id.clone();

    if let Some(task) = &task {
        tasks::start(&app, task, "organize-pages");
    }

    let worker = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || actions::organize_pdf(&worker, request))
        .await
        .map_err(|error| error.to_string())
        .and_then(|result| result);

    if let Some(task) = &task {
        tasks::finish(&app, task, &result);
    }

    result
}

// True when the password opens the PDF. Off the main thread: reading a big PDF takes a moment.
#[tauri::command]
pub async fn check_pdf_password(request: PasswordCheckRequest) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || actions::check_pdf_password(request))
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_active_tasks(app: AppHandle) -> Vec<TaskRecord> {
    tasks::list(&app)
}

#[tauri::command]
pub fn dismiss_task(app: AppHandle, id: String) {
    tasks::dismiss(&app, &id);
}

// Files dropped while a task goes on join it, at the end; false when it was already finishing.
#[tauri::command]
pub fn add_task_files(app: AppHandle, task_id: String, paths: Vec<String>) -> bool {
    app.state::<TaskFiles>().add(&task_id, paths.into_iter().map(PathBuf::from).collect())
}

// For the actions the panel runs itself ("Sacar texto"): what joined meanwhile; nothing closes the batch.
#[tauri::command]
pub fn take_task_files(app: AppHandle, task_id: String) -> Vec<String> {
    app.state::<TaskFiles>().take(Some(&task_id)).into_iter().map(|path| path.to_string_lossy().into_owned()).collect()
}

// The file in progress finishes; the next ones are not started.
#[tauri::command]
pub fn cancel_action(app: AppHandle, task_id: Option<String>) {
    actions::cancel(&app, task_id);
}

#[tauri::command]
pub fn begin_page_images(app: AppHandle, request: PageImagesRequest) -> Result<u64, String> {
    actions::begin_page_images(&app, request)
}

fn header_number<T: std::str::FromStr>(request: &Request<'_>, name: &str) -> Option<T> {
    request.headers().get(name)?.to_str().ok()?.parse().ok()
}

// One rendered page as raw bytes (no JSON), with the session and page number in headers.
#[tauri::command]
pub fn save_page_image(app: AppHandle, request: Request<'_>) -> Result<(), String> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err(PAGE_ERROR.to_string());
    };

    let session = header_number::<u64>(&request, SESSION_HEADER).ok_or(PAGE_ERROR)?;
    let page    = header_number::<u32>(&request, PAGE_HEADER).ok_or(PAGE_ERROR)?;

    save_images::save_page(SavePageParams { sessions: &app.state::<PageImageSessions>(), session, page, bytes })
}

#[tauri::command]
pub fn finish_page_images(app: AppHandle, request: FinishPageImagesRequest) -> Result<ActionReport, String> {
    actions::finish_page_images(&app, request)
}
