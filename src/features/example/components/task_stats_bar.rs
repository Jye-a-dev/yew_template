use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::components::ui::badge::{Badge, BadgeTone};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::icons::IconSearch;
use crate::features::example::stores::use_example_store;
use crate::features::example::types::TaskFilter;

#[function_component(TaskStatsBar)]
pub fn task_stats_bar() -> Html {
    let store = use_example_store();

    let on_search_input = {
        let cb = store.on_set_search.clone();
        Callback::from(move |event: InputEvent| {
            if let Some(input) = event
                .target()
                .and_then(|target| target.dyn_into::<HtmlInputElement>().ok())
            {
                cb.emit(input.value());
            }
        })
    };

    let filter_button = |target: TaskFilter, label: &'static str| {
        let active = store.filter == target;
        let cb = store.on_set_filter.clone();
        let onclick = Callback::from(move |_| cb.emit(target));
        let variant = if active {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        };

        html! {
            <Button {variant} {onclick} class="px-3 py-1.5 text-xs">
                { label }
            </Button>
        }
    };

    html! {
        <div class="flex flex-col gap-3 rounded-2xl border border-slate-800/90 bg-slate-900/60 p-4 sm:flex-row sm:items-center sm:justify-between">
            <div class="flex flex-wrap items-center gap-2">
                <Badge tone={BadgeTone::Neutral}>{ format!("Tổng: {}", store.stats.total) }</Badge>
                <Badge tone={BadgeTone::Warning}>{ format!("Đang làm: {}", store.stats.active) }</Badge>
                <Badge tone={BadgeTone::Success}>{ format!("Hoàn thành: {}", store.stats.completed) }</Badge>
            </div>

            <div class="flex flex-wrap items-center gap-2">
                <div class="relative">
                    <IconSearch class="pointer-events-none absolute top-1/2 left-2.5 h-3.5 w-3.5 -translate-y-1/2 text-slate-500" />
                    <input
                        type="search"
                        value={store.search_query.clone()}
                        oninput={on_search_input}
                        placeholder="Tìm kiếm..."
                        class="w-44 rounded-lg border border-slate-700 bg-slate-950/80 py-1.5 pr-3 pl-8 text-xs text-slate-100 placeholder:text-slate-500 focus:border-emerald-400 focus:outline-none"
                    />
                </div>

                { filter_button(TaskFilter::All, "Tất cả") }
                { filter_button(TaskFilter::Active, "Đang làm") }
                { filter_button(TaskFilter::Completed, "Xong") }
            </div>
        </div>
    }
}
