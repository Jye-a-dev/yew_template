use yew::prelude::*;

use crate::components::ui::badge::{Badge, BadgeTone};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::card::Card;
use crate::components::ui::icons::{IconCheckCircle, IconCircle, IconTrash};
use crate::features::example::stores::use_example_store;
use crate::features::example::types::TaskPriority;
use crate::utils::cn::{cn, cn_if};

#[function_component(TaskList)]
pub fn task_list() -> Html {
    let store = use_example_store();

    if store.visible_tasks.is_empty() {
        return html! {
            <Card class="py-10 text-center">
                <p class="text-sm font-medium text-slate-300">{"Không có công việc phù hợp."}</p>
                <p class="mt-1 text-xs text-slate-500">
                    {"Hãy tạo mới hoặc thay đổi bộ lọc tìm kiếm ở phía trên."}
                </p>
            </Card>
        };
    }

    html! {
        <div class="space-y-3">
            { for store.visible_tasks.iter().map(|task| {
                let id = task.id;
                let on_toggle = {
                    let cb = store.on_toggle.clone();
                    Callback::from(move |_| cb.emit(id))
                };
                let on_delete = {
                    let cb = store.on_delete.clone();
                    Callback::from(move |_| cb.emit(id))
                };

                let priority_tone = match task.priority {
                    TaskPriority::Low => BadgeTone::Neutral,
                    TaskPriority::Medium => BadgeTone::Warning,
                    TaskPriority::High => BadgeTone::Danger,
                };

                html! {
                    <Card key={task.id} class="flex items-start justify-between gap-4 p-4">
                        <div class="flex items-start gap-3">
                            <button
                                type="button"
                                onclick={on_toggle}
                                aria-label="Đổi trạng thái công việc"
                                class="mt-0.5 cursor-pointer text-emerald-400 transition-colors hover:text-emerald-300"
                            >
                                if task.completed {
                                    <IconCheckCircle class="h-5 w-5 text-emerald-400" />
                                } else {
                                    <IconCircle class="h-5 w-5 text-slate-500 hover:text-slate-300" />
                                }
                            </button>

                            <div>
                                <div class="flex flex-wrap items-center gap-2">
                                    <h3 class={cn(&[
                                        "text-sm font-medium",
                                        cn_if(task.completed, "text-slate-500 line-through"),
                                        cn_if(!task.completed, "text-slate-100"),
                                    ])}>
                                        { &task.title }
                                    </h3>
                                    <Badge tone={priority_tone}>{ task.priority.label() }</Badge>
                                </div>
                                if !task.notes.is_empty() {
                                    <p class="mt-1 text-xs text-slate-400">{ &task.notes }</p>
                                }
                            </div>
                        </div>

                        <Button variant={ButtonVariant::Danger} onclick={on_delete} class="px-2 py-1.5">
                            <IconTrash class="h-4 w-4" />
                        </Button>
                    </Card>
                }
            }) }
        </div>
    }
}
