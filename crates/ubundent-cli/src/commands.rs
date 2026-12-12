//! CLI command definitions.

use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;
use ubundent_core::{InvestigationId, OutputFormat};

/// Main CLI structure.
#[derive(Parser, Debug)]
#[command(
    name = "ubundent",
    version,
    about = "Linux execution investigation and causal debugging system"
)]
pub struct Cli {
    /// Configuration file path
    #[arg(short = 'c', long = "config", global = true)]
    pub config: Option<PathBuf>,

    /// Increase verbosity
    #[arg(short = 'v', long = "verbose", global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,

    /// Suppress non-error output
    #[arg(short = 'q', long = "quiet", global = true)]
    pub quiet: bool,

    /// Output in JSON format
    #[arg(long = "json", global = true)]
    pub json: bool,

    /// Disable colored output
    #[arg(long = "no-color", global = true)]
    pub no_color: bool,

    #[command(subcommand)]
    pub command: Commands,
}

/// Top-level commands.
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Launch and monitor an application
    Run(RunArgs),

    /// Investigation management commands
    Investigate(InvestigateArgs),

    /// Show investigation timeline
    Timeline(TimelineArgs),

    /// Show investigation relationship graph
    Graph(GraphArgs),

    /// Show investigation evidence
    Evidence(EvidenceArgs),

    /// Export investigation data
    Export(ExportArgs),

    /// Launch interactive TUI
    Tui(TuiArgs),

    /// Check system compatibility and configuration
    Doctor,

    /// Configuration management
    Config(ConfigArgs),

    /// Print version information
    Version,
}

/// Arguments for `ubundent run`.
#[derive(Args, Debug)]
pub struct RunArgs {
    /// Collection interval in milliseconds
    #[arg(short = 'i', long = "interval", default_value = "100")]
    pub interval_ms: u32,

    /// Maximum events to collect
    #[arg(short = 'm', long = "max-events", default_value = "100000")]
    pub max_events: u64,

    /// Investigation name
    #[arg(short = 'n', long = "name")]
    pub name: Option<String>,

    /// Don't capture stdout/stderr
    #[arg(long = "no-capture-stdio")]
    pub no_capture_stdio: bool,

    /// Redaction patterns for command line arguments
    #[arg(long = "redact-args", value_delimiter = ',')]
    pub redact_args: Vec<String>,

    /// Program to run (followed by its arguments)
    #[arg(last = true, required = true)]
    pub program: Vec<String>,
}

/// Arguments for `ubundent investigate`.
#[derive(Args, Debug)]
pub struct InvestigateArgs {
    #[command(subcommand)]
    pub subcommand: InvestigateSubcommand,
}

/// Investigate subcommands.
#[derive(Subcommand, Debug)]
pub enum InvestigateSubcommand {
    /// List all investigations
    List(ListArgs),

    /// Show investigation details
    Show(ShowArgs),

    /// Run causal analysis on investigation
    Analyze(AnalyzeArgs),

    /// Compare two investigations
    Compare(CompareArgs),

    /// Delete an investigation
    Delete(DeleteArgs),

    /// Re-run analysis with current engine
    Reanalyze(ReanalyzeArgs),
}

/// Arguments for `investigate list`.
#[derive(Args, Debug)]
pub struct ListArgs {
    /// Filter by application name
    #[arg(long = "app")]
    pub application: Option<String>,

    /// Filter by exit status
    #[arg(long = "exit-status")]
    pub exit_status: Option<String>,

    /// Filter by analysis status
    #[arg(long = "analysis-status")]
    pub analysis_status: Option<String>,

    /// Filter by date from
    #[arg(long = "from")]
    pub from: Option<String>,

    /// Filter by date to
    #[arg(long = "to")]
    pub to: Option<String>,

    /// Maximum results
    #[arg(short = 'l', long = "limit", default_value = "50")]
    pub limit: usize,

    /// Offset for pagination
    #[arg(long = "offset", default_value = "0")]
    pub offset: usize,

    /// Output format
    #[arg(short = 'f', long = "format", default_value = "table")]
    pub format: OutputFormat,
}

/// Arguments for `investigate show`.
#[derive(Args, Debug)]
pub struct ShowArgs {
    /// Investigation ID
    #[arg(required = true)]
    pub id: InvestigationId,

    /// Output format
    #[arg(short = 'f', long = "format", default_value = "table")]
    pub format: OutputFormat,
}

/// Arguments for `investigate analyze`.
#[derive(Args, Debug)]
pub struct AnalyzeArgs {
    /// Investigation ID
    #[arg(required = true)]
    pub id: InvestigationId,

    /// Output format
    #[arg(short = 'f', long = "format", default_value = "table")]
    pub format: OutputFormat,
}

/// Arguments for `investigate compare`.
#[derive(Args, Debug)]
pub struct CompareArgs {
    /// First investigation ID
    #[arg(required = true)]
    pub id1: InvestigationId,

    /// Second investigation ID
    #[arg(required = true)]
    pub id2: InvestigationId,

    /// Output format
    #[arg(short = 'f', long = "format", default_value = "table")]
    pub format: OutputFormat,
}

/// Arguments for `investigate delete`.
#[derive(Args, Debug)]
pub struct DeleteArgs {
    /// Investigation ID
    #[arg(required = true)]
    pub id: InvestigationId,

    /// Skip confirmation prompt
    #[arg(long = "yes", short = 'y')]
    pub yes: bool,
}

/// Arguments for `investigate reanalyze`.
#[derive(Args, Debug)]
pub struct ReanalyzeArgs {
    /// Investigation ID
    #[arg(required = true)]
    pub id: InvestigationId,
}

/// Arguments for `ubundent timeline`.
#[derive(Args, Debug)]
pub struct TimelineArgs {
    /// Investigation ID
    #[arg(required = true)]
    pub id: InvestigationId,

    /// Start time filter
    #[arg(long = "from")]
    pub from: Option<String>,

    /// End time filter
    #[arg(long = "to")]
    pub to: Option<String>,

    /// Filter by process PID
    #[arg(long = "process")]
    pub process: Option<i32>,

    /// Filter by event type
    #[arg(long = "event-type")]
    pub event_type: Option<String>,

    /// Output format
    #[arg(short = 'f', long = "format", default_value = "table")]
    pub format: OutputFormat,
}

/// Arguments for `ubundent graph`.
#[derive(Args, Debug)]
pub struct GraphArgs {
    /// Investigation ID
    #[arg(required = true)]
    pub id: InvestigationId,

    /// Output format
    #[arg(short = 'f', long = "format", default_value = "table")]
    pub format: OutputFormat,
}

/// Arguments for `ubundent evidence`.
#[derive(Args, Debug)]
pub struct EvidenceArgs {
    /// Investigation ID
    #[arg(required = true)]
    pub id: InvestigationId,

    /// Output format
    #[arg(short = 'f', long = "format", default_value = "table")]
    pub format: OutputFormat,
}

/// Arguments for `ubundent export`.
#[derive(Args, Debug)]
pub struct ExportArgs {
    /// Investigation ID
    #[arg(required = true)]
    pub id: InvestigationId,

    /// Output format
    #[arg(short = 'f', long = "format", default_value = "json")]
    pub format: OutputFormat,

    /// Output file (stdout if not specified)
    #[arg(short = 'o', long = "output")]
    pub output: Option<PathBuf>,
}

/// Arguments for `ubundent tui`.
#[derive(Args, Debug)]
pub struct TuiArgs {
    /// Investigation ID to open
    #[arg(long = "investigation")]
    pub investigation: Option<InvestigationId>,
}

/// Arguments for `ubundent config`.
#[derive(Args, Debug)]
pub struct ConfigArgs {
    #[command(subcommand)]
    pub subcommand: ConfigSubcommand,
}

/// Config subcommands.
#[derive(Subcommand, Debug)]
pub enum ConfigSubcommand {
    /// Show current configuration
    Show,
}

/// Run the CLI with the parsed arguments.
pub fn run_cli(cli: Cli) -> anyhow::Result<()> {
    use ubundent_core::{ColorMode, Config, OutputFormat};

    // Load configuration
    let config_path = cli.config.as_deref();
    let config = Config::load_with_env(config_path)?;

    // Determine output format
    let _output_format = if cli.json {
        OutputFormat::Json
    } else {
        config.output.default_format
    };

    // Determine color mode
    let _color_mode = if cli.no_color {
        ColorMode::Never
    } else {
        config.output.color
    };

    // Handle commands
    match cli.command {
        Commands::Run(args) => {
            println!("Run command not yet implemented");
            println!("Program: {:?}", args.program);
            println!("Interval: {}ms", args.interval_ms);
        }
        Commands::Investigate(args) => match args.subcommand {
            InvestigateSubcommand::List(_list_args) => {
                println!("List investigations not yet implemented");
            }
            InvestigateSubcommand::Show(show_args) => {
                println!("Show investigation not yet implemented: {}", show_args.id);
            }
            InvestigateSubcommand::Analyze(analyze_args) => {
                println!("Analyze investigation not yet implemented: {}", analyze_args.id);
            }
            InvestigateSubcommand::Compare(compare_args) => {
                println!(
                    "Compare investigations not yet implemented: {} vs {}",
                    compare_args.id1, compare_args.id2
                );
            }
            InvestigateSubcommand::Delete(delete_args) => {
                println!("Delete investigation not yet implemented: {}", delete_args.id);
            }
            InvestigateSubcommand::Reanalyze(reanalyze_args) => {
                println!("Reanalyze investigation not yet implemented: {}", reanalyze_args.id);
            }
        },
        Commands::Timeline(args) => {
            println!("Timeline not yet implemented for investigation: {}", args.id);
        }
        Commands::Graph(args) => {
            println!("Graph not yet implemented for investigation: {}", args.id);
        }
        Commands::Evidence(args) => {
            println!("Evidence not yet implemented for investigation: {}", args.id);
        }
        Commands::Export(args) => {
            println!("Export not yet implemented for investigation: {}", args.id);
        }
        Commands::Tui(args) => {
            println!("TUI not yet implemented");
            if let Some(inv_id) = args.investigation {
                println!("Investigation: {}", inv_id);
            }
        }
        Commands::Doctor => {
            println!("Doctor command not yet implemented");
        }
        Commands::Config(config_args) => match config_args.subcommand {
            ConfigSubcommand::Show => {
                println!("Configuration:");
                println!("  Database: {}", config.database.path.display());
                println!("  Collection interval: {}ms", config.collection.interval_ms);
                println!("  Max events: {}", config.collection.max_events);
                println!("  Log level: {}", config.logging.level);
                println!("  Output format: {:?}", config.output.default_format);
            }
        },
        Commands::Version => {
            println!("UBUNDENT v{}", env!("CARGO_PKG_VERSION"));
        }
    }

    Ok(())
}
