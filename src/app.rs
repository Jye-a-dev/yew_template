use yew::prelude::*;
use yew_router::prelude::*;

use crate::components::ui::icons::IconLayers;
use crate::features::example::stores::ExampleProvider;
use crate::routes::{Route, switch};

#[function_component(App)]
pub fn app() -> Html {
    html! {
        <BrowserRouter>
            <ExampleProvider>
                <div class="min-h-screen bg-slate-950 text-slate-100">
                    <header class="border-b border-slate-800/80 bg-slate-950/80 backdrop-blur">
                        <div class="mx-auto flex max-w-5xl items-center justify-between px-4 py-3.5 sm:px-6">
                            <Link<Route> to={Route::Home} classes="flex items-center gap-2 text-sm font-semibold text-white">
                                <IconLayers class="h-5 w-5 text-emerald-400" />
                                <span>{"yew_template"}</span>
                            </Link<Route>>

                            <nav class="flex items-center gap-4 text-sm text-slate-300">
                                <Link<Route> to={Route::Home} classes="transition-colors hover:text-emerald-300">
                                    {"Trang chủ"}
                                </Link<Route>>
                                <Link<Route> to={Route::About} classes="transition-colors hover:text-emerald-300">
                                    {"Kiến trúc"}
                                </Link<Route>>
                            </nav>
                        </div>
                    </header>

                    <main class="mx-auto max-w-5xl px-4 py-8 sm:px-6">
                        <Switch<Route> render={switch} />
                    </main>
                </div>
            </ExampleProvider>
        </BrowserRouter>
    }
}
