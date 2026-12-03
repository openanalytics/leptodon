// Leptodon
//
// Copyright (C) 2025-2026 Open Analytics NV
//
// ===========================================================================
//
// This program is free software: you can redistribute it and/or modify it
// under the terms of the Apache License as published by The Apache Software
// Foundation, either version 2 of the License, or (at your option) any later
// version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT
// ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS
// FOR A PARTICULAR PURPOSE. See the Apache License for more details.
//
// You should have received a copy of the Apache License along with this program.
// If not, see <http://www.apache.org/licenses/>
use leptodon_proc_macros::generate_docs;
use leptos::html::Input;
use leptos::logging::debug_log;
use leptos::oco::Oco;
use leptos::prelude::ClassAttribute;
use leptos::prelude::Effect;
use leptos::prelude::ElementChild;
use leptos::prelude::For;
use leptos::prelude::Get;
use leptos::prelude::GetUntracked;
use leptos::prelude::GlobalAttributes;
use leptos::prelude::NodeRef;
use leptos::prelude::NodeRefAttribute;
use leptos::prelude::OnAttribute;
use leptos::prelude::RwSignal;
use leptos::prelude::Set;
use leptos::prelude::Update;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::{IntoView, component, view};
use std::collections::HashMap;
use std::fmt::Display;
use std::hash::Hash;

use crate::class_list;
use crate::class_list::reactive_class::MaybeReactiveClass;
use crate::form_input::Label;

// The selection-indicating orb's style
const RADIO_OPTION_CLASSES: &str = "w-4 h-4 text-neutral-primary border-default-medium rounded-full checked:border-oa-blue focus:ring-2 focus:outline-none focus:ring-brand-subtle border border-default dark:border-gray-700 appearance-none";
// Label right of orb
const RADIO_OPTION_LABEL_CLASSES: &str =
    "w-full py-3 select-none ms-2 text-sm font-medium text-gray-900 dark:text-gray-100";

const RADIO_LIST_GROUP_CLASSES: &str =
    "border border-default dark:border-gray-700 rounded-lg shadow-sm";

/// Required for form components that allow a user to select generic elements.
/// Such elements must have a value (provided by this trait) to be submitted with the form.
pub trait FormValue {
    /// Value sent with the surrounding Form.
    fn value(&self) -> Oco<'static, str>;
}

#[generate_docs]
/// A list of options where the user can choose at most one.
#[component]
pub fn Radio<T>(
    /// Html id
    #[prop(optional, into)]
    id: Oco<'static, str>,
    /// Name identifier for form submission
    #[prop(into)]
    name: Oco<'static, str>,
    /// Extra style classes
    #[prop(optional, into)]
    class: MaybeReactiveClass,
    /// Label for the radio-button menu.
    #[prop(optional, into)]
    label: String,
    /// Whether selecting an option is required for form submission.
    #[prop(optional, into)]
    required: bool,
    /// Value of the selected element
    #[prop(optional, into)]
    selected: RwSignal<Option<T>>,
    /// Available radio options
    #[prop(optional, into)]
    options: RwSignal<Vec<T>>,
) -> impl IntoView
where
    T: FormValue + Display + Clone + Eq + Hash + Send + Sync + 'static,
{
    let checked_input = NodeRef::<Input>::new();
    let fields: RwSignal<HashMap<T, NodeRef<Input>>> = RwSignal::new(HashMap::new());
    Effect::watch(
        move || options.get(),
        move |new, _, _| {
            if let Some(selected_value) = selected.get_untracked()
                && !new.contains(&selected_value)
            {
                selected.set(None);
            }
        },
        false,
    );

    // We use `fields.get().len()` as a DOM mounted signal, it gets populated with node-refs in the For loop below.
    // Needs to update on mount to ensure DOM<->signal sync after mounting ref 37678
    Effect::watch(
        move || (selected.get(), fields.get().len()),
        move |(new, _), _, _| {
            let fields_snapshot = fields.get_untracked();
            for (opt, node_ref) in fields_snapshot.iter() {
                if let Some(input) = node_ref.get_untracked() {
                    input.set_checked(new.as_ref() == Some(opt));
                }
            }
            if let Some(n) = new.as_ref()
                && let Some(node_ref) = fields_snapshot.get(n)
                && let Some(input) = node_ref.get_untracked()
            {
                checked_input.load(&input);
            }
        },
        true,
    );
    view! {
        <div class=class_list!(class)>
            <Label label=label required>
                <ul class=class_list!(
                    "w-48 bg-oa-gray dark:bg-gray-700 flex flex-col gap-px overflow-hidden",
                    RADIO_LIST_GROUP_CLASSES
                )>
                    <For
                        each=move || options.get()
                        key=|option: &T| {
                            option.clone()
                        }
                        children=move |option| {
                            let id = format!("{}-{}", id, option.value());
                            let node_ref = NodeRef::<Input>::new();
                            fields.update(|fields| {
                                fields.insert(option.clone(), node_ref);
                            });
                            view! {
                                <li class="w-full bg-white dark:bg-gray-900"
                                    on:click=move |_| {
                                        if let Some(input) = node_ref.get() {
                                            // Uncheck prev checked input
                                            if let Some(checked_input) = checked_input.get() {
                                                checked_input.set_checked(false);
                                            }
                                            // Check current input
                                            checked_input.load(&input);
                                            // Store current input as current-checked
                                            input.set_checked(true);
                                            // Update selected option for outside observation.
                                            selected.set(Some(option.clone()));
                                        }
                                    }
                                >
                                    <label class="flex items-center ps-3">
                                        <input
                                            id=id.clone()
                                            class=RADIO_OPTION_CLASSES
                                            value=option.value()
                                            name=name.clone()
                                            type="radio"
                                            node_ref=node_ref
                                            required=required
                                            on:change={
                                                let option = option.clone();
                                                move |_| {
                                                    debug_log!("change handler");

                                                    if let Some(input) = node_ref.get() && input.checked() {
                                                        let select = option.clone();

                                                        debug_log!("selecting radio opt {select}");
                                                        // Store current input as current-checked
                                                        checked_input.load(&input);
                                                        // Update selected option for outside observation.
                                                        selected.set(Some(select));
                                                    }
                                                }
                                            }
                                            // Initial checked, becomes unused after programatically checking elements.
                                            checked={
                                                let option = option.clone();
                                                move || selected.get() == Some(option.clone())
                                            }
                                        />
                                        <span class=RADIO_OPTION_LABEL_CLASSES>{option.to_string()}</span>
                                    </label>
                                </li>
                            }
                        }
                    />
                </ul>
            </Label>
        </div>
    }
}

impl FormValue for u8 {
    fn value(&self) -> Oco<'static, str> {
        Oco::Owned(self.to_string())
    }
}
impl FormValue for u16 {
    fn value(&self) -> Oco<'static, str> {
        Oco::Owned(self.to_string())
    }
}
impl FormValue for u32 {
    fn value(&self) -> Oco<'static, str> {
        Oco::Owned(self.to_string())
    }
}
impl FormValue for u64 {
    fn value(&self) -> Oco<'static, str> {
        Oco::Owned(self.to_string())
    }
}
impl FormValue for u128 {
    fn value(&self) -> Oco<'static, str> {
        Oco::Owned(self.to_string())
    }
}

impl FormValue for i8 {
    fn value(&self) -> Oco<'static, str> {
        Oco::Owned(self.to_string())
    }
}
impl FormValue for i16 {
    fn value(&self) -> Oco<'static, str> {
        Oco::Owned(self.to_string())
    }
}
impl FormValue for i32 {
    fn value(&self) -> Oco<'static, str> {
        Oco::Owned(self.to_string())
    }
}
impl FormValue for i64 {
    fn value(&self) -> Oco<'static, str> {
        Oco::Owned(self.to_string())
    }
}
impl FormValue for i128 {
    fn value(&self) -> Oco<'static, str> {
        Oco::Owned(self.to_string())
    }
}

impl FormValue for f32 {
    fn value(&self) -> Oco<'static, str> {
        Oco::Owned(self.to_string())
    }
}
impl FormValue for f64 {
    fn value(&self) -> Oco<'static, str> {
        Oco::Owned(self.to_string())
    }
}

impl FormValue for String {
    fn value(&self) -> Oco<'static, str> {
        Oco::Owned(self.to_string())
    }
}
