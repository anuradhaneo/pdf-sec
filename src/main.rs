use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use clap::{CommandFactory, Parser, ValueEnum, error::ErrorKind};
use lopdf::encryption::crypt_filters::{Aes256CryptFilter, CryptFilter};
use lopdf::{
    Dictionary, Document, EncryptionState, EncryptionVersion, LoadOptions, Object, Permissions,
};

/// Add a password to a PDF file, or remove it.
///
/// Writes the result next to the input file (e.g. `report.pdf` ->
/// `report_protected.pdf` or `report_unlocked.pdf`), or to the path given with --output.
#[derive(Parser, Debug)]
#[command(name = "pdf-sec", version, arg_required_else_help = true)]
struct Cli {
    /// What to do with the PDF's password
    #[arg(value_enum, ignore_case = true)]
    action: Action,

    /// add: the new password to set. remove: the PDF's current password (user or owner)
    password: String,

    /// Path to the PDF file
    input: PathBuf,

    /// Name/path for the output file. A bare file name is placed in the
    /// input file's directory
    #[arg(short, long, value_name = "FILE")]
    output: Option<PathBuf>,

    /// Suffix appended to the input file name when --output is not given
    /// [default: _protected for add, _unlocked for remove]
    #[arg(short, long)]
    suffix: Option<String>,

    /// Overwrite the output file if it already exists
    #[arg(short, long)]
    force: bool,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    /// Protect an unprotected PDF with a password (AES-256)
    Add,
    /// Remove the password from a protected PDF
    Remove,
}

impl Action {
    fn default_suffix(self) -> &'static str {
        match self {
            Action::Add => "_protected",
            Action::Remove => "_unlocked",
        }
    }
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            match e.kind() {
                // --help, --version, and help shown for running with no arguments
                ErrorKind::DisplayHelp
                | ErrorKind::DisplayVersion
                | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => e.exit(),
                // On missing arguments show the full argument list and usage, not just the error line.
                ErrorKind::MissingRequiredArgument => {
                    eprintln!("error: missing required argument(s)\n");
                    eprintln!("{}", Cli::command().render_help());
                }
                _ => {
                    let _ = e.print();
                }
            }
            if let Some(hint) = dash_password_hint() {
                eprintln!("{hint}");
            }
            return ExitCode::from(2);
        }
    };

    match run(&cli) {
        Ok(out) => {
            match cli.action {
                Action::Add => println!("Password added: {}", out.display()),
                Action::Remove => println!("Password removed: {}", out.display()),
            }
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}

/// A password starting with '-' is read as an option (e.g. `-secret` as `-s ecret`), which
/// shows up as a confusing "missing argument" error. Explain that when a command line fails.
fn dash_password_hint() -> Option<String> {
    // A single-dash word longer than a short option (`-secret`, parsed as `-s ecret`) is most
    // likely a password. `-o<file>` is a normal attached value, so it is left out.
    let args: Vec<String> = std::env::args().skip(1).take_while(|a| a != "--").collect();
    let suspicious = args.iter().find(|a| {
        a.len() > 2 && a.starts_with('-') && !a.starts_with("--") && !a.starts_with("-o")
    })?;
    let action = args
        .iter()
        .find(|a| a.eq_ignore_ascii_case("add") || a.eq_ignore_ascii_case("remove"))
        .map_or("add", String::as_str)
        .to_ascii_lowercase();
    Some(format!(
        "\nnote: '{suspicious}' was read as an option. If it is your password, put it after '--', \
         with any options before it:\n  pdf-sec {action} -- {suspicious} file.pdf"
    ))
}

fn run(cli: &Cli) -> Result<PathBuf, String> {
    // Arguments in the old or wrong order (`add file.pdf secret`) put a file name in the password.
    // Refuse, rather than protect a PDF with its own file name as the password.
    if Path::new(&cli.password).is_file() {
        return Err(format!(
            "the password '{}' is the name of an existing file; check the argument order: \
             pdf-sec <ACTION> <PASSWORD> <INPUT>",
            cli.password
        ));
    }
    if !cli.input.exists() {
        return Err(format!("input file not found: {}", cli.input.display()));
    }
    if !cli.input.is_file() {
        return Err(format!("input is not a file: {}", cli.input.display()));
    }
    if cli.action == Action::Add && cli.password.is_empty() {
        return Err("the new password must not be empty".into());
    }

    let suffix = cli.suffix.as_deref().unwrap_or(cli.action.default_suffix());
    let output = output_path(&cli.input, cli.output.as_deref(), suffix);
    if same_file(&cli.input, &output) {
        return Err("output path must differ from the input file".into());
    }
    if output.exists() && !cli.force {
        return Err(format!(
            "output file already exists: {} (use --force to overwrite)",
            output.display()
        ));
    }

    let bytes = std::fs::read(&cli.input)
        .map_err(|e| format!("cannot read {}: {e}", cli.input.display()))?;

    let mut doc = match cli.action {
        Action::Add => add_password(&bytes, &cli.password)?,
        Action::Remove => remove_password(&bytes, &cli.password)?,
    };

    save_atomically(&mut doc, &output)?;
    Ok(output)
}

/// Save to a temporary file next to the output, then rename it into place, so a failed save
/// never leaves a half-written PDF (or a damaged one when overwriting with --force).
fn save_atomically(doc: &mut Document, output: &Path) -> Result<(), String> {
    let name = output.file_name().unwrap_or_default().to_string_lossy();
    let tmp = output.with_file_name(format!(".{name}.pdf-sec-tmp"));
    let result = doc
        .save(&tmp)
        .map(drop)
        .and_then(|()| std::fs::rename(&tmp, output));
    if let Err(e) = result {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("cannot write {}: {e}", output.display()));
    }
    Ok(())
}

/// Encrypt an unprotected PDF with AES-256 (PDF 2.0 security handler, revision 6).
/// The password is both the user password (to open) and the owner password, so
/// whoever knows it has full access; all permissions are granted.
fn add_password(bytes: &[u8], password: &str) -> Result<Document, String> {
    let mut doc = Document::load_mem(bytes).map_err(|e| match e {
        lopdf::Error::InvalidPassword | lopdf::Error::Decryption(_) => {
            "PDF is already password protected; remove its password first".to_string()
        }
        other => format!("not a valid PDF file ({other})"),
    })?;
    if doc.is_encrypted() || doc.was_encrypted() {
        return Err("PDF is already password protected; remove its password first".into());
    }

    let mut file_key = [0u8; 32];
    getrandom::fill(&mut file_key)
        .map_err(|e| format!("cannot generate an encryption key: {e}"))?;

    let aes256: Arc<dyn CryptFilter> = Arc::new(Aes256CryptFilter);
    let state = EncryptionState::try_from(EncryptionVersion::V5 {
        encrypt_metadata: true,
        crypt_filters: BTreeMap::from([(b"StdCF".to_vec(), aes256)]),
        file_encryption_key: &file_key,
        stream_filter: b"StdCF".to_vec(),
        string_filter: b"StdCF".to_vec(),
        owner_password: password,
        user_password: password,
        permissions: Permissions::all(),
    })
    .map_err(|e| format!("cannot set up encryption: {e}"))?;

    // AES-256 (revision 6) is part of PDF 2.0, and of PDF 1.7 with Adobe extension level 8.
    // Declare that, so readers that check the version accept the file.
    declare_aes256_support(&mut doc);

    doc.encrypt(&state)
        .map_err(|e| format!("encryption failed: {e}"))?;
    Ok(doc)
}

fn declare_aes256_support(doc: &mut Document) {
    if doc.version.as_str() >= "2.0" {
        return;
    }
    if doc.version.as_str() < "1.7" {
        doc.version = "1.7".to_string();
    }
    if let Ok(catalog) = doc.catalog_mut() {
        let mut adbe = Dictionary::new();
        adbe.set("BaseVersion", Object::Name(b"1.7".to_vec()));
        adbe.set("ExtensionLevel", Object::Integer(8));
        let mut extensions = match catalog.get(b"Extensions").and_then(Object::as_dict) {
            Ok(existing) => existing.clone(),
            Err(_) => Dictionary::new(),
        };
        extensions.set("ADBE", Object::Dictionary(adbe));
        catalog.set("Extensions", Object::Dictionary(extensions));
    }
}

/// Decrypt a protected PDF with its current password and drop its encryption.
fn remove_password(bytes: &[u8], password: &str) -> Result<Document, String> {
    // The reader decrypts every object while loading when it can authenticate the password
    // (it tries the empty user password first, so owner-password-only files also open).
    let mut doc = Document::load_mem_with_options(bytes, LoadOptions::with_password(password))
        .map_err(|e| match e {
            lopdf::Error::InvalidPassword | lopdf::Error::Decryption(_) => {
                "incorrect password".to_string()
            }
            other => format!("not a valid PDF file ({other})"),
        })?;

    if !doc.was_encrypted() {
        return Err("PDF is not password protected; nothing to do".into());
    }

    // Drop the /Encrypt dictionary and the key so the document is saved in the clear.
    if let Some(Ok(id)) = doc.trailer.remove(b"Encrypt").map(|o| o.as_reference()) {
        doc.objects.remove(&id);
    }
    doc.encryption_state = None;
    Ok(doc)
}

/// Resolve the output path: explicit name (relative names go next to the input), else input stem + suffix.
fn output_path(input: &Path, output: Option<&Path>, suffix: &str) -> PathBuf {
    let dir = input.parent().unwrap_or_else(|| Path::new(""));
    match output {
        Some(o) if o.components().count() == 1 => dir.join(o),
        Some(o) => o.to_path_buf(),
        None => {
            let stem = input.file_stem().unwrap_or_default().to_string_lossy();
            let ext = input
                .extension()
                .map_or_else(|| "pdf".into(), |e| e.to_string_lossy().into_owned());
            dir.join(format!("{stem}{suffix}.{ext}"))
        }
    }
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}
