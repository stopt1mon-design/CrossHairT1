// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
//! Todo lo que depende de Windows.

mod app;
mod gfx;
mod image;
mod pages;
mod panels;
mod sys;
mod ui;
mod update;

pub fn run() -> i32 {
    app::run()
}
