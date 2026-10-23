/*
 * This file is part of espanso.
 *
 * Copyright (C) 2019-2021 Federico Terzi
 *
 * espanso is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * espanso is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with espanso.  If not, see <https://www.gnu.org/licenses/>.
 */

fn cc_config() {
    if cfg!(not(feature = "wayland")) {
        println!("cargo:rerun-if-changed=src/x11/native/native.h");
        println!("cargo:rerun-if-changed=src/x11/native/native.c");
        cc::Build::new()
            .cpp(true)
            .include("src/x11/native/clip")
            .include("src/x11/native")
            .file("src/x11/native/clip/clip.cpp")
            .file("src/x11/native/clip/clip_x11.cpp")
            .file("src/x11/native/clip/image.cpp")
            .file("src/x11/native/native.cpp")
            .compile("espansoclipboardx11");

        println!("cargo:rustc-link-search=native=/usr/lib/x86_64-linux-gnu/");
        println!("cargo:rustc-link-lib=static=espansoclipboardx11");
        println!("cargo:rustc-link-lib=dylib=xcb");
        println!("cargo:rustc-link-lib=dylib=stdc++");
    } else {
        // Nothing to compile on wayland
    }
}

fn main() {
    cc_config();
}
