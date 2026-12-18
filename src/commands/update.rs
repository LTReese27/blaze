use residuum_core::util::FatalError;

#[derive(clap::Args)]
pub(super) struct UpdateArgs {
    #[arg(long)]
    pub check: bool,
    #[arg(long, short)]
    pub yes: bool,
}

#[tracing::instrument(skip_all)]
pub(super) async fn run_update_command(args: &UpdateArgs) -> Result<(), FatalError> {
    use residuum_hub::update;

    let current = blaze::BUILD_INFO.version;
    println!("blaze: checking for updates...");

    let latest = update::fetch_latest_version().await?;

    if update::is_up_to_date(current, &latest) {
        println!("blaze: already up to date ({current})");
        return Ok(());
    }

    println!("blaze: current version: {current}");
    println!("blaze: latest version:  {latest}");

    if args.check {
        return Ok(());
    }

    println!("blaze: downloading and installing {latest}...");

    let installed = update::download_and_install(current, &latest).await?;
    println!("blaze: updated to {latest}");
    if installed.verification == update::ReleaseVerification::Unverified {
        println!(
            "blaze: this update couldn't be verified — the release had no checksum to check the download against"
        );
    }

    if let Ok(pid_path) = blaze::daemon::pid_file_path()
        && let Ok(pid) = blaze::daemon::read_pid_file(&pid_path)
        && blaze::daemon::is_process_running(pid)
    {
        if args.yes {
            let gateway_addr = super::resolve_gateway_addr(&residuum_config::residuum_root()?);
            let url = format!("http://{gateway_addr}/api/hub/update/restart");
            let response = match super::hub_client::local_hub_client().build() {
                Ok(client) => client.post(&url).send().await,
                Err(e) => Err(e),
            };
            match response {
                Ok(resp) if resp.status().is_success() => {
                    println!("blaze: restart signal sent to gateway (pid {pid})");
                }
                Ok(resp) => {
                    println!(
                        "blaze: failed to signal gateway restart (status {}) — restart it manually",
                        resp.status()
                    );
                }
                Err(e) => {
                    println!(
                        "blaze: failed to signal gateway restart ({e}) — restart it manually"
                    );
                }
            }
        } else {
            println!(
                "blaze: gateway is still running (pid {pid}) — restart it to use the new version"
            );
        }
    }

    Ok(())
}
