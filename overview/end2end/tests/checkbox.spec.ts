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
import { test, expect } from "@playwright/test";

// Checkboxs are interactive
test("Checkbox interactivity", async ({ page }) => {
  await page.goto("/test_checkbox");

  await page.waitForLoadState("networkidle");
  await expect(page).toHaveTitle("Test Checkbox");

  // Test generic button functionality
  // div around checkbox
  let checkbox = page.getByTestId("checkbox");
  let checkbox_disp = page.getByTestId("checkbox-disp");
  // <input> elem
  let checkbox_input = checkbox.getByRole("checkbox");
  let btn_on = page.getByTestId("btn-on");
  let btn_off = page.getByTestId("btn-off");

  async function check_checkbox_state(state: boolean) {
    if (state) {
      await expect(checkbox_disp).toHaveText("true");
      await expect(checkbox_input).toBeChecked();
    } else {
      await expect(checkbox_disp).toHaveText("false");
      await expect(checkbox_input).not.toBeChecked();
    }
  }

  await check_checkbox_state(true);
  await btn_off.click();
  await check_checkbox_state(false);
  await btn_on.click();
  await check_checkbox_state(true);
  await checkbox_input.click();
  await check_checkbox_state(false);
  await checkbox.locator("label").click();
  await check_checkbox_state(true);
});

// The controlled checkbox sits in a padded div with a clickhandler on that div which flips the checkbox via an rwsignal
test("Controlled checkbox", async ({ page }) => {
  await page.goto("/test_checkbox");

  await page.waitForLoadState("networkidle");
  await expect(page).toHaveTitle("Test Checkbox");

  let padded_div = page.getByTestId("padded-checkbox-wrapper");
  let padded_disp = page.getByTestId("padded-checkbox-disp");

  let padded_input = padded_div.getByRole("checkbox");
  let padded_label = padded_div.locator("label");

  async function assert_checked(checked: boolean) {
    await expect(padded_disp).toHaveText(checked.toString());
    await expect(padded_input).toBeChecked({ checked });
  }

  await assert_checked(true);

  await padded_div.click({ position: { x: 2, y: 2 } });
  await assert_checked(false);

  await padded_input.click();
  await assert_checked(true);

  await padded_label.click();
  await assert_checked(false);

  // sanity check
  await padded_div.click({ position: { x: 2, y: 2 } });
  await assert_checked(true);
});
