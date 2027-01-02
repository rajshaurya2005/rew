fn main() {
    let _ = (
        std::any::type_name::<rew_core::types::RunId>(),
        std::any::type_name::<rew_oracle::spec::OracleClass>(),
        std::any::type_name::<rew_agents::Suspect>(),
        std::any::type_name::<dyn rew_sandbox::SandboxProbeClient>(),
    );
}
