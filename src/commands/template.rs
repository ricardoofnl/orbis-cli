use anyhow::Result;

use crate::cli::{TemplateArgs, TemplateCommand};
use crate::scaffold;

pub fn run(args: TemplateArgs) -> Result<()> {
    match args.command {
        TemplateCommand::List => {
            println!("{:<22} DESCRIPTION", "TEMPLATE");
            for info in scaffold::list() {
                println!("{:<22} {}", info.name, info.description);
            }
            Ok(())
        }
    }
}
