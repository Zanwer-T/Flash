// SPDX-FileCopyrightText: 2024 Chris Heywood
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::{SystemTime, UNIX_EPOCH};

/// Fetch seconds since epoch
#[allow(dead_code)]
pub fn epoch_seconds() -> f64 {
    let start = SystemTime::now();
    let since_the_epoch = start.duration_since(UNIX_EPOCH).unwrap();
    since_the_epoch.as_secs_f64()
}
