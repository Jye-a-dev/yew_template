use yew::prelude::*;

use crate::components::ui::badge::{Badge, BadgeTone};
use crate::components::ui::icons::IconSparkles;
use crate::config::env::APP_ENV;
use crate::features::example::api::tasks_endpoint;
use crate::features::example::components::task_form::TaskForm;
use crate::features::example::components::task_list::TaskList;
use crate::features::example::components::task_stats_bar::TaskStatsBar;

#[function_component(ExampleWorkspace)]
pub fn example_workspace() -> Html {
    let endpoint = use_memo((), |()| tasks_endpoint());

    html! {
        <section class="space-y-6">
            <div class="space-y-3">
                <Badge tone={BadgeTone::Success}>
                    <IconSparkles class="h-3.5 w-3.5" />
                    <span>{"Yew 0.23 CSR • Rust Wasm • Tailwind CSS v4"}</span>
                </Badge>

                <h1 class="text-3xl font-bold tracking-tight text-white sm:text-4xl">
                    {"Yew Feature-Based Template"}
                </h1>
                <p class="max-w-2xl text-sm leading-relaxed text-slate-400">
                    {"Kiến trúc Thin Routes + Feature-Based Hybrid sử dụng 100% Function Components & Hooks ("}
                    <code class="text-emerald-300">{"use_state"}</code>{", "}
                    <code class="text-emerald-300">{"use_effect_with"}</code>{", "}
                    <code class="text-emerald-300">{"use_memo"}</code>{", "}
                    <code class="text-emerald-300">{"use_context"}</code>
                    {"). API Endpoint hiện tại: "}
                    <code class="rounded bg-slate-900 px-1.5 py-0.5 text-xs text-slate-300">{ (*endpoint).clone() }</code>
                    {" • App URL: "}
                    <code class="rounded bg-slate-900 px-1.5 py-0.5 text-xs text-slate-300">{ APP_ENV.app_url }</code>
                </p>
            </div>

            <TaskStatsBar />

            <div class="grid gap-6 lg:grid-cols-12">
                <div class="lg:col-span-5">
                    <TaskForm />
                </div>
                <div class="lg:col-span-7">
                    <TaskList />
                </div>
            </div>
        </section>
    }
}
