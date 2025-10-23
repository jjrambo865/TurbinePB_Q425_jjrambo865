# Task Completion Counter - Solana Program

## Use Case
A decentralized task management counter that tracks user productivity on-chain. Users can add tasks, mark them complete, and track their progress immutably on Solana.

## User Story
As a productivity-focused user, I want to track my task completion on the blockchain so that I have an immutable record of my progress that cannot be altered or lost.

## Architecture

### Components
- **Task Account**: Stores user tasks and completion stats
- **User Wallet**: Signs transactions to update task status
- **Solana Program**: Handles task operations

### Data Structure
```
TaskAccount {
    user: Pubkey,           // Owner of the tasks
    total_tasks: u64,       // All tasks created
    completed_tasks: u64,   // Successfully completed
    pending_tasks: u64      // Awaiting completion
}
```

### Operations
1. **Initialize**: Create new task account for user
2. **Add Task**: Increment total and pending counters
3. **Complete Task**: Move task from pending to completed
4. **Reset**: Clear all counters

## Architecture Diagram
```
┌─────────────────┐
│   User Wallet   │
└────────┬────────┘
         │
         │ Signs Transactions
         │
         ▼
┌─────────────────────────┐
│  Task Counter Program   │
│  (Solana Smart Contract)│
└────────┬────────────────┘
         │
         │ Reads/Writes
         │
         ▼
┌─────────────────────────┐
│     Task Account        │
│  ┌──────────────────┐   │
│  │ user: Pubkey     │   │
│  │ total: 10        │   │
│  │ completed: 7     │   │
│  │ pending: 3       │   │
│  └──────────────────┘   │
└─────────────────────────┘
```

## Prerequisites
- Rust 1.81+
- Solana CLI 2.2+
- Anchor 0.31+
- Node.js 22+

## Build
```bash
anchor build
```

## Test
```bash
solana-test-validator

# In another terminal
anchor test --skip-local-validator
```

## Deploy
```bash
solana-test-validator

# In another terminal
anchor deploy
```

## Program ID
9nzGfUWsjczhxU7M2XfnvB7GnRvyjKztY9BdRCi4sFMo

## Testing Coverage
The test suite validates:
- Account initialization with correct default values
- Adding single and multiple tasks
- Completing tasks with proper counter updates
- Attempting to complete when no pending tasks (error case)
- Resetting all counters to zero