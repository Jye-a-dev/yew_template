mod app;
mod components;
mod config;
mod features;
mod routes;
mod utils;

use crate::app::App;

fn main() {
    yew::Renderer::<App>::new().render();
}
