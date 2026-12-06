use landlock::{RestrictSelf, RulesetAttr, RulesetCreated, RulesetCreatedAttr};

fn sandbox() -> Result<(), landlock::RulesetError> {
    let access = landlock::AccessFs::ReadDir | landlock::AccessFs::ReadFile;
    let rule = landlock::path_beneath_rules(["/tmp"], access);
    let _status = landlock::Ruleset::default().handle_access(access)?.create()?.add_rules(rule)?.restrict_self()?;
    Ok(())
}

fn main() {
    // landlock: the kernel's file-system sandbox; seccompiler: a seccomp filter in Rust.
    let _ = sandbox().is_ok();
    let filter = seccompiler::SeccompFilter::new(
        std::collections::BTreeMap::new(),
        seccompiler::SeccompAction::Allow,
        seccompiler::SeccompAction::Allow,
        seccompiler::TargetArch::x86_64,
    )
    .unwrap();
    let program: seccompiler::BpfProgram = filter.try_into().unwrap();
    let _ = seccompiler::apply_filter(&program).is_ok();
}
