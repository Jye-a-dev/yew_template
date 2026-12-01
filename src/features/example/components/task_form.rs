use wasm_bindgen::JsCast;
use web_sys::{HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement};
use yew::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::card::Card;
use crate::components::ui::icons::IconPlus;
use crate::features::example::schemas::CreateTaskSchema;
use crate::features::example::stores::use_example_store;
use crate::features::example::types::TaskPriority;

#[function_component(TaskForm)]
pub fn task_form() -> Html {
    let store = use_example_store();
    let title = use_state(String::new);
    let notes = use_state(String::new);
    let priority = use_state(|| TaskPriority::Medium);
    let errors = use_state(Vec::<String>::new);

    let on_title_input = {
        let title = title.clone();
        Callback::from(move |event: InputEvent| {
            if let Some(input) = event
                .target()
                .and_then(|target| target.dyn_into::<HtmlInputElement>().ok())
            {
                title.set(input.value());
            }
        })
    };

    let on_notes_input = {
        let notes = notes.clone();
        Callback::from(move |event: InputEvent| {
            if let Some(textarea) = event
                .target()
                .and_then(|target| target.dyn_into::<HtmlTextAreaElement>().ok())
            {
                notes.set(textarea.value());
            }
        })
    };

    let on_priority_change = {
        let priority = priority.clone();
        Callback::from(move |event: Event| {
            if let Some(select) = event
                .target()
                .and_then(|target| target.dyn_into::<HtmlSelectElement>().ok())
            {
                priority.set(TaskPriority::parse(&select.value()));
            }
        })
    };

    let on_submit = {
        let title = title.clone();
        let notes = notes.clone();
        let priority = priority.clone();
        let errors = errors.clone();
        let on_add = store.on_add.clone();

        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();

            let payload = CreateTaskSchema {
                title: (*title).trim().to_owned(),
                notes: (*notes).trim().to_owned(),
                priority: *priority,
            };

            let validation_errors = payload.validate_errors();
            if !validation_errors.is_empty() {
                errors.set(validation_errors);
                return;
            }

            on_add.emit(payload);
            title.set(String::new());
            notes.set(String::new());
            priority.set(TaskPriority::Medium);
            errors.set(Vec::new());
        })
    };

    let on_reset = {
        let title = title.clone();
        let notes = notes.clone();
        let priority = priority.clone();
        let errors = errors.clone();

        Callback::from(move |_| {
            title.set(String::new());
            notes.set(String::new());
            priority.set(TaskPriority::Medium);
            errors.set(Vec::new());
        })
    };

    html! {
        <Card>
            <h2 class="text-base font-semibold text-white">{"Tạo công việc mới"}</h2>
            <p class="mt-1 text-xs text-slate-400">
                {"Dữ liệu được kiểm tra tự động bằng crate "}
                <code class="rounded bg-slate-800 px-1.5 py-0.5 text-emerald-300">{"validator"}</code>
                {" trước khi lưu vào Context & LocalStorage."}
            </p>

            <form onsubmit={on_submit} class="mt-4 space-y-3">
                <div>
                    <label for="task-title" class="block text-xs font-medium text-slate-300">
                        {"Tiêu đề"}
                    </label>
                    <input
                        id="task-title"
                        type="text"
                        value={(*title).clone()}
                        oninput={on_title_input}
                        placeholder="Ví dụ: Tích hợp API với gloo-net..."
                        class="mt-1 w-full rounded-lg border border-slate-700 bg-slate-950/80 px-3 py-2 text-sm text-slate-100 placeholder:text-slate-500 focus:border-emerald-400 focus:outline-none"
                    />
                </div>

                <div>
                    <label for="task-notes" class="block text-xs font-medium text-slate-300">
                        {"Ghi chú"}
                    </label>
                    <textarea
                        id="task-notes"
                        rows="2"
                        value={(*notes).clone()}
                        oninput={on_notes_input}
                        placeholder="Mô tả ngắn (tối đa 160 ký tự)..."
                        class="mt-1 w-full rounded-lg border border-slate-700 bg-slate-950/80 px-3 py-2 text-sm text-slate-100 placeholder:text-slate-500 focus:border-emerald-400 focus:outline-none"
                    />
                </div>

                <div class="flex flex-wrap items-end justify-between gap-3">
                    <div>
                        <label for="task-priority" class="block text-xs font-medium text-slate-300">
                            {"Độ ưu tiên"}
                        </label>
                        <select
                            id="task-priority"
                            value={priority.as_str()}
                            onchange={on_priority_change}
                            class="mt-1 rounded-lg border border-slate-700 bg-slate-950/80 px-3 py-2 text-sm text-slate-100 focus:border-emerald-400 focus:outline-none"
                        >
                            <option value="low" selected={*priority == TaskPriority::Low}>{"Thấp"}</option>
                            <option value="medium" selected={*priority == TaskPriority::Medium}>{"Trung bình"}</option>
                            <option value="high" selected={*priority == TaskPriority::High}>{"Cao"}</option>
                        </select>
                    </div>

                    <div class="flex items-center gap-2">
                        <Button variant={ButtonVariant::Ghost} onclick={on_reset}>
                            <span>{"Làm mới"}</span>
                        </Button>
                        <Button variant={ButtonVariant::Primary} button_type="submit">
                            <IconPlus class="h-4 w-4" />
                            <span>{"Thêm công việc"}</span>
                        </Button>
                    </div>
                </div>

                if !errors.is_empty() {
                    <ul class="space-y-1 rounded-lg border border-rose-500/30 bg-rose-500/10 p-3 text-xs text-rose-300">
                        { for errors.iter().map(|err| html! { <li>{ err }</li> }) }
                    </ul>
                }
            </form>
        </Card>
    }
}
