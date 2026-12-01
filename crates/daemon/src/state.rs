use std::collections::BTreeSet;
use std::path::PathBuf;

use metrics_exporter_prometheus::PrometheusHandle;
use nightbridge_core::{api_token::ApiToken, config::AppConfig, identity::Keypair, paths};
use nightbridge_protocol_localsend_v2::server::LocalSendReceivePolicy;

use crate::{events::EventBus, Args};

#[derive(Clone)]
pub(crate) struct DaemonState {
    pub(crate) alias: String,
    pub(crate) identity: Keypair,
    pub(crate) fingerprint: String,
    pub(crate) trust_db_path: PathBuf,
    pub(crate) inbox_dir: PathBuf,
    pub(crate) localsend_port: u16,
    pub(crate) localsend_receive_policy: LocalSendReceivePolicy,
    pub(crate) trusted_localsend_fingerprints: BTreeSet<String>,
    pub(crate) trusted_localsend_fingerprints_file: Option<PathBuf>,
    pub(crate) native_port: u16,
    pub(crate) api_token: ApiToken,
    pub(crate) config: AppConfig,
    pub(crate) metrics: Option<PrometheusHandle>,
    pub(crate) events: EventBus,
}

impl DaemonState {
    #[cfg(test)]
    pub(crate) fn from_args(
        args: &Args,
        identity: Keypair,
        fingerprint: String,
        api_token: ApiToken,
        config: AppConfig,
    ) -> Self {
        Self::from_args_with_metrics(args, identity, fingerprint, api_token, config, None)
    }

    pub(crate) fn from_args_with_metrics(
        args: &Args,
        identity: Keypair,
        fingerprint: String,
        api_token: ApiToken,
        config: AppConfig,
        metrics: Option<PrometheusHandle>,
    ) -> Self {
        Self {
            alias: args.alias.clone(),
            identity,
            fingerprint,
            trust_db_path: args.trust_db.clone().unwrap_or_else(paths::trust_db_file),
            inbox_dir: args
                .inbox
                .clone()
                .or_else(|| config.localsend.inbox_dir.as_ref().map(PathBuf::from))
                .unwrap_or_else(paths::default_inbox),
            localsend_port: args.localsend_port,
            localsend_receive_policy: crate::localsend_receive_policy(
                args.localsend_receive_policy,
                &config.localsend,
            )
            .expect("validated LocalSend receive policy should map to runtime policy"),
            trusted_localsend_fingerprints: config
                .localsend
                .trusted_fingerprints
                .iter()
                .chain(args.trusted_localsend_fingerprint.iter())
                .cloned()
                .collect(),
            trusted_localsend_fingerprints_file: config
                .localsend
                .trusted_fingerprints_file
                .as_ref()
                .map(PathBuf::from),
            native_port: args.native_port,
            api_token,
            config,
            metrics,
            events: EventBus::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use clap::Parser;
    use nightbridge_core::{
        api_token::ApiToken,
        config::{AppConfig, LocalSendConfig},
        identity::{Fingerprint, Keypair},
    };
    use nightbridge_protocol_localsend_v2::server::LocalSendReceivePolicy;

    use crate::{paths, state::DaemonState, Args};

    #[test]
    fn state_from_args_preserves_runtime_inputs() {
        let args = Args::parse_from([
            "daemon",
            "--alias",
            "workstation",
            "--trust-db",
            "/tmp/nightbridge-trust.db",
            "--inbox",
            "/tmp/nightbridge-inbox",
            "--localsend-port",
            "4444",
            "--localsend-receive-policy",
            "trusted",
            "--trusted-localsend-fingerprint",
            "ios-fingerprint",
            "--native-port",
            "4445",
        ]);
        let identity = Keypair::generate();
        let fingerprint = Fingerprint::from_pubkey(&identity.public_bytes()).to_string();
        let api_token = ApiToken::new("temporary-token").unwrap();

        let state = DaemonState::from_args(
            &args,
            identity,
            fingerprint.clone(),
            api_token,
            AppConfig::default(),
        );

        assert_eq!(state.alias, "workstation");
        assert_eq!(state.fingerprint, fingerprint);
        assert_eq!(state.trust_db_path, PathBuf::from("/tmp/nightbridge-trust.db"));
        assert_eq!(state.inbox_dir, PathBuf::from("/tmp/nightbridge-inbox"));
        assert_eq!(state.localsend_port, 4444);
        assert_eq!(state.localsend_receive_policy, LocalSendReceivePolicy::Trusted);
        assert!(state.trusted_localsend_fingerprints.contains("ios-fingerprint"));
        assert_eq!(state.native_port, 4445);
        assert_eq!(state.api_token.expose_secret(), "temporary-token");
        assert_eq!(state.config, AppConfig::default());
        assert_eq!(state.events.subscriber_count(), 0);
    }

    #[test]
    fn state_from_args_uses_default_trust_db() {
        let args = Args::parse_from(["daemon"]);
        let identity = Keypair::generate();
        let fingerprint = Fingerprint::from_pubkey(&identity.public_bytes()).to_string();

        let state = DaemonState::from_args(
            &args,
            identity,
            fingerprint,
            ApiToken::new("token").unwrap(),
            AppConfig::default(),
        );

        assert_eq!(state.trust_db_path, paths::trust_db_file());
    }

    #[test]
    fn state_from_args_uses_configured_inbox_when_cli_inbox_is_absent() {
        let args = Args::parse_from(["daemon"]);
        let identity = Keypair::generate();
        let fingerprint = Fingerprint::from_pubkey(&identity.public_bytes()).to_string();
        let config = AppConfig {
            localsend: LocalSendConfig {
                inbox_dir: Some("/srv/nightbridge/inbox".to_string()),
                ..LocalSendConfig::default()
            },
            ..AppConfig::default()
        };

        let state = DaemonState::from_args(
            &args,
            identity,
            fingerprint,
            ApiToken::new("token").unwrap(),
            config,
        );

        assert_eq!(state.inbox_dir, PathBuf::from("/srv/nightbridge/inbox"));
    }

    #[test]
    fn state_from_args_cli_inbox_overrides_configured_inbox() {
        let args = Args::parse_from(["daemon", "--inbox", "/tmp/cli-inbox"]);
        let identity = Keypair::generate();
        let fingerprint = Fingerprint::from_pubkey(&identity.public_bytes()).to_string();
        let config = AppConfig {
            localsend: LocalSendConfig {
                inbox_dir: Some("/srv/nightbridge/inbox".to_string()),
                ..LocalSendConfig::default()
            },
            ..AppConfig::default()
        };

        let state = DaemonState::from_args(
            &args,
            identity,
            fingerprint,
            ApiToken::new("token").unwrap(),
            config,
        );

        assert_eq!(state.inbox_dir, PathBuf::from("/tmp/cli-inbox"));
    }

    #[test]
    fn state_uses_configured_localsend_fingerprints_file() {
        let args = Args::parse_from(["daemon"]);
        let identity = Keypair::generate();
        let fingerprint = Fingerprint::from_pubkey(&identity.public_bytes()).to_string();
        let config = AppConfig {
            localsend: LocalSendConfig {
                receive_policy: "trusted".to_string(),
                inbox_dir: None,
                trusted_fingerprints: vec!["inline-fingerprint".to_string()],
                trusted_fingerprints_file: Some("/etc/night-bridge/localsend-trusted.txt".into()),
            },
            ..AppConfig::default()
        };

        let state = DaemonState::from_args(
            &args,
            identity,
            fingerprint,
            ApiToken::new("token").unwrap(),
            config,
        );

        assert_eq!(state.localsend_receive_policy, LocalSendReceivePolicy::Trusted);
        assert!(state.trusted_localsend_fingerprints.contains("inline-fingerprint"));
        assert_eq!(
            state.trusted_localsend_fingerprints_file,
            Some(PathBuf::from("/etc/night-bridge/localsend-trusted.txt"))
        );
    }
}
