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
import { test, expect, Locator, Page } from "@playwright/test";

// Asserts that an input DOM value is equal to the value + that the input is visible.
const expect_shown = async (locator: Locator, value: string) => {
  await expect(locator).toBeVisible();
  await expect(locator).toHaveValue(value);
};

const expect_select_shown = async (
  page: Page,
  selector: string,
  value: string,
) => {
  const select = page.locator(selector);
  await expect(select).toBeVisible();
  await expect(select).toHaveValue(value);
  await expect(select.locator("option:checked")).toHaveText(value);
};

const expect_valid_initial_values = async (page: Page) => {
  await expect_shown(page.locator("#iv-text"), "valid text");
  await expect_shown(page.locator("#iv-textarea"), "initial textarea");
  await expect_shown(page.locator("#iv-number"), "5");
  await expect_select_shown(page, "#iv-select", "3");
  await expect_select_shown(page, "#iv-maybe", "7");
  await expect(page.locator("#iv-radio-2")).toBeVisible();
  await expect(page.locator("#iv-radio-2")).toBeChecked();
  await expect_shown(page.locator("#iv-date"), "2025-06-15");
};

// Checks that illegal values don't propagate to the DOM. Ideally this is restricted on the type level someday.
const expect_invalid_rejected = async (page: Page) => {
  await expect(page.locator("#iv-select-invalid")).toHaveValue("");
  await expect(page.locator("#iv-maybe-invalid")).toHaveValue("");
  await expect(
    page.locator('input[name="iv-radio-invalid"]:checked'),
  ).toHaveCount(0);
  await expect(page.locator("#iv-date-invalid")).toHaveValue("");
};

test("Initial values from external signals are applied on direct load", async ({
  page,
}) => {
  await page.goto("/test_initial_values");
  await page.waitForLoadState("networkidle");
  await expect(page).toHaveTitle("Test Initial Values");
  await expect_valid_initial_values(page);
  await expect_invalid_rejected(page);
});

test("Initial values from external signals are applied after a wasm-triggered navigation", async ({
  page,
}) => {
  await page.goto("/test_initial_values_entry");
  await page.waitForLoadState("networkidle");
  await expect(page).toHaveTitle("Initial Values Entry");
  await page.getByRole("link", { name: "go to initial values" }).click();
  await expect(page).toHaveTitle("Test Initial Values");
  await expect_valid_initial_values(page);
  await expect_invalid_rejected(page);
});
