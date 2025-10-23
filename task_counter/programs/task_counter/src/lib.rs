use anchor_lang::prelude::*;

declare_id!("9nzGfUWsjczhxU7M2XfnvB7GnRvyjKztY9BdRCi4sFMo");

#[program]
pub mod task_counter {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, user: Pubkey) -> Result<()> {
        let task_account = &mut ctx.accounts.task_account;
        task_account.user = user;
        task_account.total_tasks = 0;
        task_account.completed_tasks = 0;
        task_account.pending_tasks = 0;
        Ok(())
    }

    pub fn add_task(ctx: Context<UpdateTask>) -> Result<()> {
        let task_account = &mut ctx.accounts.task_account;
        task_account.total_tasks += 1;
        task_account.pending_tasks += 1;
        msg!("Task added. Total: {}", task_account.total_tasks);
        Ok(())
    }

    pub fn complete_task(ctx: Context<UpdateTask>) -> Result<()> {
        let task_account = &mut ctx.accounts.task_account;
        require!(task_account.pending_tasks > 0, ErrorCode::NoPendingTasks);
        task_account.completed_tasks += 1;
        task_account.pending_tasks -= 1;
        msg!("Task completed. Completed: {}, Pending: {}", 
            task_account.completed_tasks, 
            task_account.pending_tasks
        );
        Ok(())
    }

    pub fn reset_counter(ctx: Context<UpdateTask>) -> Result<()> {
        let task_account = &mut ctx.accounts.task_account;
        task_account.total_tasks = 0;
        task_account.completed_tasks = 0;
        task_account.pending_tasks = 0;
        msg!("Counter reset");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = signer,
        space = 8 + TaskAccount::INIT_SPACE
    )]
    pub task_account: Account<'info, TaskAccount>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateTask<'info> {
    #[account(mut)]
    pub task_account: Account<'info, TaskAccount>,
    pub signer: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct TaskAccount {
    pub user: Pubkey,
    pub total_tasks: u64,
    pub completed_tasks: u64,
    pub pending_tasks: u64,
}

#[error_code]
pub enum ErrorCode {
    #[msg("No pending tasks to complete")]
    NoPendingTasks,
}
