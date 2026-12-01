use gloo::storage::{LocalStorage, Storage};

use crate::config::env::APP_ENV;
use crate::features::example::types::{TaskItem, TaskPriority};

const STORAGE_KEY: &str = "yew_template.example.tasks.v1";

pub fn tasks_endpoint() -> String {
    format!("{}/tasks", APP_ENV.api_base_url.trim_end_matches('/'))
}

pub fn default_seed_tasks() -> Vec<TaskItem> {
    vec![
        TaskItem {
            id: 1,
            title: "Khởi tạo kiến trúc Thin Routes + Feature-Based Hybrid".to_owned(),
            notes: "Tách biệt routes mỏng với nghiệp vụ trong src/features/example/.".to_owned(),
            priority: TaskPriority::High,
            completed: true,
        },
        TaskItem {
            id: 2,
            title: "Kiểm thử validate form với crate validator".to_owned(),
            notes: "Thử gửi tiêu đề dưới 3 ký tự để xem thông báo lỗi realtime.".to_owned(),
            priority: TaskPriority::Medium,
            completed: false,
        },
        TaskItem {
            id: 3,
            title: "Kết nối Tailwind CSS v4 với Trunk build pipeline".to_owned(),
            notes: "Dùng @import \"tailwindcss\"; trong src/styles/global.css.".to_owned(),
            priority: TaskPriority::Low,
            completed: false,
        },
    ]
}

pub fn load_tasks() -> Vec<TaskItem> {
    LocalStorage::get::<String>(STORAGE_KEY)
        .ok()
        .and_then(|raw| serde_json::from_str::<Vec<TaskItem>>(&raw).ok())
        .filter(|items| !items.is_empty())
        .unwrap_or_else(default_seed_tasks)
}

pub fn save_tasks(tasks: &[TaskItem]) {
    if let Ok(serialized) = serde_json::to_string(tasks) {
        let _ = LocalStorage::set(STORAGE_KEY, serialized);
    }
}
