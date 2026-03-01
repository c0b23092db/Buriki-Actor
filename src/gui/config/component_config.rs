use dioxus::prelude::*;

#[component]
pub fn CheckboxItem(label:&'static str, checked: bool, on_change: EventHandler<bool>) -> Element {
    rsx! {
        label {
            class: "flex items-center py-2 px-4 space-x-2 cursor-pointer select-none",
            input {
                r#type: "checkbox",
                class: "w-4 h-4",
                checked: checked,
                onchange: move |event| {
                    on_change.call(event.checked());
                }
            }
            span { class: "text-sm", "{label}" }
        }
    }
}

#[component]
pub fn LabeledContainer(label:&'static str, element:Element) -> Element {
    rsx! {
        article {
            class: "p-1",
            h3 {
                class: "text-2xl p-1 font-semibold",
                "{label}"
            }
            { element }
        }
    }
}
