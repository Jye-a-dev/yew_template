use yew::prelude::*;

use crate::utils::cn::cn;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeTone {
    #[default]
    Neutral,
    Success,
    Warning,
    Danger,
}

#[derive(Properties, PartialEq)]
pub struct BadgeProps {
    #[prop_or_default]
    pub tone: BadgeTone,
    #[prop_or_default]
    pub class: AttrValue,
    #[prop_or_default]
    pub children: Html,
}

#[function_component(Badge)]
pub fn badge(props: &BadgeProps) -> Html {
    let tone_classes = match props.tone {
        BadgeTone::Neutral => "border-slate-700 bg-slate-800/80 text-slate-300",
        BadgeTone::Success => "border-emerald-500/30 bg-emerald-500/10 text-emerald-300",
        BadgeTone::Warning => "border-amber-500/30 bg-amber-500/10 text-amber-300",
        BadgeTone::Danger => "border-rose-500/30 bg-rose-500/10 text-rose-300",
    };

    let classes = cn(&[
        "inline-flex items-center gap-1 rounded-full border px-2.5 py-0.5 text-xs font-medium",
        tone_classes,
        props.class.as_str(),
    ]);

    html! {
        <span class={classes}>{ props.children.clone() }</span>
    }
}
