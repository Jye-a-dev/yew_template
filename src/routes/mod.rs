use yew::prelude::*;
use yew_router::prelude::*;

use crate::components::ui::card::Card;
use crate::features::example::components::example_workspace::ExampleWorkspace;

#[derive(Clone, Routable, PartialEq, Eq)]
pub enum Route {
    #[at("/")]
    Home,
    #[at("/about")]
    About,
    #[not_found]
    #[at("/404")]
    NotFound,
}

/// Thin route switcher delegating UI & business logic to feature modules.
pub fn switch(route: Route) -> Html {
    match route {
        Route::Home => html! { <ExampleWorkspace /> },
        Route::About => html! {
            <Card class="space-y-3">
                <h1 class="text-2xl font-bold text-white">{"Kiến trúc Yew Template"}</h1>
                <p class="text-sm leading-relaxed text-slate-400">
                    {"Template áp dụng Thin Routes (src/routes/) kết hợp Feature-Based Hybrid (src/features/<feature>/) với Function Components + Hooks hiện đại."}
                </p>
                <div>
                    <Link<Route> to={Route::Home} classes="text-sm font-medium text-emerald-400 hover:text-emerald-300">
                        {"← Quay lại trang chủ"}
                    </Link<Route>>
                </div>
            </Card>
        },
        Route::NotFound => html! {
            <Card class="space-y-3 text-center">
                <h1 class="text-2xl font-bold text-white">{"404 — Không tìm thấy trang"}</h1>
                <Link<Route> to={Route::Home} classes="text-sm font-medium text-emerald-400 hover:text-emerald-300">
                    {"Về trang chủ"}
                </Link<Route>>
            </Card>
        },
    }
}
