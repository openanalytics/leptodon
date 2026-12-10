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
use crate::button::{Button, ButtonAppearance, ButtonShape};
use crate::class_list;
use crate::icon::Icon;
use crate::icon::icon_data::IconRef;
use crate::link::Link;
use crate::util::callback::BoxOneCallback;
use leptodon_proc_macros::generate_docs;
use leptos::either::Either;
use leptos::prelude::*;
use leptos::{IntoView, component, view};
use web_sys::MouseEvent;

const DROPDOWN_STYLE: &str = "absolute translate-y-1 z-30 bg-white divide-y divide-gray-100 rounded-lg shadow w-44 dark:bg-gray-700";
const DROPDOWN_LIST_STYLE: &str = "py-2 text-sm text-gray-700 dark:text-gray-200";
const DROPDOWN_ITEM_STYLE: &str =
    "block px-4 py-2 w-full hover:bg-gray-100 dark:hover:bg-gray-600 dark:hover:text-white";

#[generate_docs]
#[component]
pub fn Dropdown(
    /// Dropdown id
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// How the dropdown aligns to its parent.
    #[prop(default = AlignmentAnchor::default(), into)]
    alignment: AlignmentAnchor,
    /// Write true to display the dropdown, false to hide.
    #[prop(into)]
    is_visible: ReadSignal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <div id=move || id.get() class=class_list![
            DROPDOWN_STYLE, ("hidden", move || !*is_visible.read()),
            match alignment {
                AlignmentAnchor::BottomLeft => "left-0 right-auto",
                AlignmentAnchor::BottomRight => "right-0 left-auto",
            }
        ]>
            <ul class=DROPDOWN_LIST_STYLE>
                {children()}
            </ul>
        </div>
    }
}

pub type AutoClose = bool;
pub type SetVisibleCallback = WriteSignal<bool>;

#[generate_docs]
/// An item in a dropdown menu.
/// This item can take contexts via [leptus::context::provide_context]:
///   context 1: [AutoClose] to indicate wether clicking this item should close the dropdown.
///   context 2: [SetVisibleCallback] to communicate back to the context-providing component (e.g. [crate::button::DropdownButton]) that it should hide its dropdown.
#[component]
pub fn DropdownButtonItem(
    /// Extra classes appened to the item's default style
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Icon shown next to the label.
    #[prop(optional, into)]
    icon: MaybeProp<IconRef>,
    /// Label for the dropdown item
    #[prop(into)]
    label: String,
    /// Items in the dropdown must have an action:
    #[prop(into)]
    on_click: BoxOneCallback<MouseEvent>,
) -> impl IntoView {
    let auto_close: bool = use_context::<AutoClose>().unwrap_or_default();
    let set_visible = use_context::<SetVisibleCallback>();

    view! {
        <li>
            <Button
                appearance=ButtonAppearance::Minimal
                shape=ButtonShape::Square
                class=class_list![DROPDOWN_ITEM_STYLE, class]
                on_click=move |e| {
                    // Call the provided click handler
                    on_click(e);

                    // Handle the closing of the dropdown
                    if let Some(set_visible) = set_visible && auto_close {
                        // close -> not visible
                        *set_visible.write() = false;
                    }
                }
            >
                {if let Some(icon) = icon.get() {
                    Either::Left(view! { <Icon icon=icon/> })
                } else {
                    Either::Right(())
                }}
                { label }
            </Button>
        </li>
    }
}

#[generate_docs]
/// A link in a dropdown menu.
#[component]
pub fn DropdownLinkItem(
    /// href
    #[prop(into)]
    href: Signal<String>,
    /// Label for the dropdown item
    #[prop(into)]
    label: Signal<String>,
    /// Extra classes appened to the item's default style
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Icon shown next to the label.
    #[prop(optional, into)]
    icon: MaybeProp<IconRef>,
) -> impl IntoView {
    let auto_close: bool = use_context::<AutoClose>().unwrap_or_default();
    let set_visible = use_context::<SetVisibleCallback>();

    view! {
        <li>
            <Link
                href=move || href.get()
                class=class_list![DROPDOWN_ITEM_STYLE, class]
                on:click=move |_| {
                    // Handle the closing of the dropdown
                    if let Some(set_visible) = set_visible && auto_close {
                        // close -> not visible
                        *set_visible.write() = false;
                    }
                }
            >
                {if let Some(icon) = icon.get() {
                    Either::Left(view! { <Icon icon=icon/> })
                } else {
                    Either::Right(())
                }}
                { label }
            </Link>
        </li>
    }
}

/// Points at which the dropdown can be aligned
#[derive(Default, Clone, Copy)]
pub enum AlignmentAnchor {
    #[default]
    BottomLeft,
    BottomRight,
    // Unsupported by firefox currently:
    //   https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Anchor_positioning
    //   https://bugzilla.mozilla.org/show_bug.cgi?id=1838746
    //   It offers fallback rendering positions when a position causes an overflow.
    // Auto
}
