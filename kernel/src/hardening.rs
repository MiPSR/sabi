#![allow(dead_code)]

pub struct HardeningConfig {
    pub kpti: bool,
    pub smep: bool,
    pub smap: bool,
}

pub struct CpuFeatures {
    pub has_kpti: bool,
    pub has_smep: bool,
    pub has_smap: bool,
}

impl HardeningConfig {
    pub const fn relaxed() -> Self {
        Self {
            kpti: false,
            smep: false,
            smap: false,
        }
    }
}

pub fn detect_cpu_features() -> CpuFeatures {
    CpuFeatures {
        has_kpti: true,
        has_smep: true,
        has_smap: true,
    }
}

pub fn build_hardening_config() -> HardeningConfig {
    let features = detect_cpu_features();
    HardeningConfig {
        kpti: features.has_kpti,
        smep: features.has_smep,
        smap: features.has_smap,
    }
}

pub fn apply_hardening(_config: &HardeningConfig) {}
