use yew::prelude::*;

use crate::utils::cn::cn;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Ghost,
    Danger,
}

#[derive(Properties, PartialEq)]
pub struct ButtonProps {
    #[prop_or_default]
    pub variant: ButtonVariant,
    #[prop_or("button".into())]
    pub button_type: AttrValue,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub class: AttrValue,
    #[prop_or_default]
    pub onclick: Callback<MouseEvent>,
    #[prop_or_default]
    pub children: Html,
}

#[function_component(Button)]
pub fn button(props: &ButtonProps) -> Html {
    let variant_classes = match props.variant {
        ButtonVariant::Primary => {
            "bg-emerald-500 text-slate-950 hover:bg-emerald-400 focus-visible:ring-emerald-400"
        }
        ButtonVariant::Secondary => {
            "border border-slate-700 bg-slate-800/80 text-slate-100 hover:bg-slate-700/80 focus-visible:ring-slate-500"
        }
        ButtonVariant::Ghost => {
            "text-slate-300 hover:bg-slate-800 hover:text-white focus-visible:ring-slate-500"
        }
        ButtonVariant::Danger => {
            "text-rose-400 hover:bg-rose-500/15 hover:text-rose-300 focus-visible:ring-rose-400"
        }
    };

    let classes = cn(&[
        "inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg px-3.5 py-2 text-sm font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 disabled:cursor-not-allowed disabled:opacity-50",
        variant_classes,
        props.class.as_str(),
    ]);

    html! {
        <button
            type={props.button_type.clone()}
            disabled={props.disabled}
            onclick={props.onclick.clone()}
            class={classes}
        >
            { props.children.clone() }
        </button>
    }
}
