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
use leptodon::button::Button;
use leptodon::checkbox::Checkbox;
use leptos::prelude::AddAnyAttr;
use leptos::prelude::ClassAttribute;
use leptos::prelude::CustomAttribute;
use leptos::prelude::ElementChild;
use leptos::prelude::Get;
use leptos::prelude::OnAttribute;
use leptos::prelude::Set;
use leptos::prelude::StyleAttribute;
use leptos::reactive::traits::Update;
use leptos::{IntoView, component, prelude::RwSignal, view};
use leptos_meta::Title;

#[component]
pub fn TestCheckbox() -> impl IntoView {
    let checked = RwSignal::new(true);
    let padded_checked = RwSignal::new(true);
    view! {
        <Title text="Test Checkbox"/>
        <p data-testid="checkbox-disp">
            {move || checked.get().to_string()}
        </p>
        <Checkbox
            class="my-3"
            checked=checked
            attr:data-testid="checkbox"
        >
            Test Label
        </Checkbox>
        <br/>
        <p data-testid="padded-checkbox-disp">
            {move || padded_checked.get().to_string()}
        </p>
        <div
            data-testid="padded-checkbox-wrapper"
            class="my-3 inline-block rounded bg-gray-100"
            style:padding="24px"
            on:click=move |_| {
                padded_checked.update(|inner| *inner = !*inner);
            }
        >
            <Checkbox checked=padded_checked controlled=true>
                Padded Label
            </Checkbox>
        </div>
        <br/>
        <Button on_click=move |_| {
            checked.set(true);
        } attr:data-testid="btn-on">
            On
        </Button>
        <Button on_click=move |_| {
            checked.set(false);
        } attr:data-testid="btn-off">
        Off
        </Button>
    }
}
