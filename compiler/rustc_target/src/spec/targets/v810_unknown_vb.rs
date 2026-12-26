use crate::spec::{
    Arch, Cc, LinkerFlavor, Lld, PanicStrategy, RelocModel, StdCrate, StdSupport, Target,
    TargetMetadata, TargetOptions,
};

pub(crate) fn target() -> Target {
    let base = opts();
    Target {
        llvm_target: "v810-unknown-vb".into(),
        metadata: TargetMetadata {
            description: Some("V810 (Virtual Boy)".into()),
            tier: Some(3),
            host_tools: Some(false),
            std: Some(false),
            standard_library_support: StdSupport::from_crate(StdCrate::Core),
        },
        pointer_width: 32,
        data_layout: "e-p:32:32-i32:32-i64:32-f32:32-a:0:32-n32:32-S32".into(),
        arch: Arch::V810,
        options: base,
    }
}

fn opts() -> TargetOptions {
    TargetOptions {
        abi_return_struct_as_int: true,
        cpu: "vb".into(),
        crt_static_default: true,
        crt_static_respected: true,
        features: "+gprel".into(),
        linker_flavor: LinkerFlavor::Gnu(Cc::No, Lld::Yes),
        linker: Some("rust-lld".into()),
        panic_strategy: PanicStrategy::Abort,
        relocation_model: RelocModel::Static,
        ..
    }
}
