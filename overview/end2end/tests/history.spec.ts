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

// Checks that the displayed signal value `display` and the html input `control` stay in agreement.
const expect_in_sync = async (display: Locator, control: Locator) => {
  await expect(async () => {
    const shown = (await control.inputValue()).trim();
    const signal = ((await display.textContent()) ?? "").trim();
    expect(signal).toBe(shown);
  }).toPass({ timeout: 5000 });
};

// Same idea for radio groups, where "the value" is which radio is checked.
const expect_radio_in_sync = async (page: Page, display: Locator) => {
  await expect(async () => {
    const signal = ((await display.textContent()) ?? "").trim();
    if (signal === "") {
      await expect(
        page.locator('input[name="favorite_number"]:checked'),
      ).toHaveCount(0);
    } else {
      await expect(page.locator(`#radio-${signal}`)).toBeChecked();
    }
  }).toPass({ timeout: 5000 });
};

const goto = async (page: Page, url: string) => {
  await page.goto(url);
  await page.waitForLoadState("networkidle");
};

test("select stays in sync with its signal across back/forward", async ({
  page,
}) => {
  await goto(page, "/test_select");
  await page.locator("#set-5").click();
  await expect(page.locator("#sel")).toHaveValue("5");
  await expect(page.locator("#selected-display")).toHaveText("5");

  await goto(page, "/test_radio");
  await page.goBack();
  await page.waitForLoadState("networkidle");
  await expect(page).toHaveTitle("Test Select");
  await expect_in_sync(page.locator("#selected-display"), page.locator("#sel"));

  await page.goForward();
  await page.waitForLoadState("networkidle");
  await expect(page).toHaveTitle("Test Radio");
});

test("select stays in sync with its signal across a reload", async ({
  page,
}) => {
  await goto(page, "/test_select");
  await page.locator("#set-5").click();
  await expect(page.locator("#sel")).toHaveValue("5");

  await page.reload();
  await page.waitForLoadState("networkidle");
  await expect_in_sync(page.locator("#selected-display"), page.locator("#sel"));
});

test("radio stays in sync with its signal across back/forward", async ({
  page,
}) => {
  await goto(page, "/test_radio");
  await page.locator("#set-5").click();
  await expect(page.locator("#radio-5")).toBeChecked();
  await expect(page.locator("#selected-display")).toHaveText("5");

  await goto(page, "/test_select");
  await page.goBack();
  await page.waitForLoadState("networkidle");
  await expect(page).toHaveTitle("Test Radio");
  await expect_radio_in_sync(page, page.locator("#selected-display"));

  await page.goForward();
  await page.waitForLoadState("networkidle");
  await expect(page).toHaveTitle("Test Select");
});

test("radio stays in sync with its signal across a reload", async ({
  page,
}) => {
  await goto(page, "/test_radio");
  await page.locator("#set-5").click();
  await expect(page.locator("#radio-5")).toBeChecked();

  await page.reload();
  await page.waitForLoadState("networkidle");
  await expect_radio_in_sync(page, page.locator("#selected-display"));
});

test("text input stays in sync with its signal across back/forward", async ({
  page,
}) => {
  await goto(page, "/test_inputs");
  const input = page.locator("#text-input");
  const display = page.locator("#text-input-display");
  await input.click();
  await input.fill("history");
  await expect(display).toHaveText("history");
  await expect_in_sync(display, input);

  await goto(page, "/test_radio");
  await page.goBack();
  await page.waitForLoadState("networkidle");
  await expect(page).toHaveTitle("Test Inputs");
  await expect_in_sync(display, input);

  await page.goForward();
  await page.waitForLoadState("networkidle");
  await expect(page).toHaveTitle("Test Radio");
});

test("text input stays in sync with its signal across a reload", async ({
  page,
}) => {
  await goto(page, "/test_inputs");
  const input = page.locator("#text-input");
  await input.click();
  await input.fill("history");
  await expect(page.locator("#text-input-display")).toHaveText("history");

  await page.reload();
  await page.waitForLoadState("networkidle");
  await expect_in_sync(
    page.locator("#text-input-display"),
    page.locator("#text-input"),
  );
});
