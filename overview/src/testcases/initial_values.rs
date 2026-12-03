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
use chrono::NaiveDate;
use leptodon::date_picker::DatePicker;
use leptodon::input::NumberInput;
use leptodon::input::NumberInputConfigProps;
use leptodon::input::TextInput;
use leptodon::link::Link;
use leptodon::radio::Radio;
use leptodon::select::{MaybeSelect, Select};
use leptodon::textarea::TextArea;
use leptos::{IntoView, component, prelude::RwSignal, view};
use leptos_meta::Title;

#[component]
pub fn TestInitialValues() -> impl IntoView {
    let text = RwSignal::new("valid text".to_string());
    let textarea = RwSignal::new("initial textarea".to_string());
    let number = RwSignal::new(5u32);
    let numbers = RwSignal::new((1u8..=10).collect::<Vec<u8>>());
    let select_valid = RwSignal::new(3u8);
    let select_invalid = RwSignal::new(99u8);
    let maybe_valid = RwSignal::new(Some(7u8));
    let maybe_invalid = RwSignal::new(Some(42u8));
    let radio_valid = RwSignal::new(Some(2u8));
    let radio_invalid = RwSignal::new(Some(99u8));
    let date_valid = RwSignal::new(Some(NaiveDate::from_ymd_opt(2025, 6, 15).unwrap()));
    let date_invalid = RwSignal::new(Some(NaiveDate::from_ymd_opt(2030, 1, 1).unwrap()));
    let min_date = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let max_date = NaiveDate::from_ymd_opt(2025, 12, 31).unwrap();

    view! {
        <Title text="Test Initial Values"/>
        <TextInput id="iv-text" label="Text" value=text />
        <TextArea id="iv-textarea" label="Textarea" value=textarea />
        <NumberInput<u32>
            id="iv-number"
            label="Number"
            value=number
            number_config={ NumberInputConfigProps::<u32>::builder().max(10).build() }
        />
        <Select id="iv-select" label="Select valid" selected=select_valid options=numbers />
        <Select id="iv-select-invalid" label="Select invalid" selected=select_invalid options=numbers />
        <MaybeSelect id="iv-maybe" label="Maybe valid" selected=maybe_valid options=numbers />
        <MaybeSelect id="iv-maybe-invalid" label="Maybe invalid" selected=maybe_invalid options=numbers />
        <Radio id="iv-radio" name="iv-radio" label="Radio valid" selected=radio_valid options=numbers />
        <Radio id="iv-radio-invalid" name="iv-radio-invalid" label="Radio invalid" selected=radio_invalid options=numbers />
        <DatePicker id="iv-date" label="Date valid" value=date_valid min_date max_date />
        <DatePicker id="iv-date-invalid" label="Date invalid" value=date_invalid min_date max_date />
    }
}

#[component]
pub fn TestInitialValuesEntry() -> impl IntoView {
    view! {
        <Title text="Initial Values Entry"/>
        <Link href="/test_initial_values">"go to initial values"</Link>
    }
}
