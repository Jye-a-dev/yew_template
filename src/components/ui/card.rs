use yew::prelude::*;

use crate::utils::cn::cn;

#[derive(Properties, PartialEq)]
pub struct CardProps {
    #[prop_or_default]
    pub class: AttrValue,
    #[prop_or_default]
    pub children: Html,
}

#[function_component(Card)]
pub fn card(props: &CardProps) -> Html {
    let classes = cn(&[
        "rounded-2xl border border-slate-800/90 bg-slate-900/75 p-5 shadow-lg shadow-slate-950/40 backdrop-blur",
        props.class.as_str(),
    ]);

    html! {
        <div class={classes}>{ props.children.clone() }</div>
    }
}
