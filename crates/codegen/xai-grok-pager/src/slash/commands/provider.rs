use crate::app::actions::Action;
use crate::slash::command::{CommandExecCtx, CommandResult, SlashCommand, slash_meta};

pub struct ProviderCommand;
impl SlashCommand for ProviderCommand {
    slash_meta! {
        name: "provider",
        description: "Manage model provider credentials",
        usage: "/provider",
        offered_when_session_less: true,
    }
    fn run(&self, _ctx: &mut CommandExecCtx, _args: &str) -> CommandResult {
        CommandResult::Action(Action::OpenProviders)
    }
}
