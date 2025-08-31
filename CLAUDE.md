# Solana BORG - Implementation Approach

## Overview
Solana BORG is a port of the Metalex BORG system to Solana, providing granular access control and policy enforcement for Squads Protocol v4 multisigs.

## Architecture Pattern: Direct Integration Pattern

We import Squads v4 as a crate and wrap its functionality directly. This approach:
- Extends Squads functionality without CPI overhead
- Provides tighter integration and control
- Reduces transaction costs (no CPI)
- Maintains all Squads features while adding policy layer

## Core Components

### 1. BorgPolicy Account (PDA)
- Associated with each Squads multisig via seeds: `[b"borg_policy", multisig_pubkey]`
- Stores:
  - Policy mode (whitelist/blacklist/unrestricted)
  - Whitelisted/blacklisted programs and methods
  - Parameter constraints for instructions
  - Cooldown periods
  - Native SOL transfer limits
  - Legal agreement URIs

### 2. BorgAuth
- Hierarchical role-based access control
- Roles: OWNER (99), ADMIN (98), PRIVILEGED (97), custom roles
- Controls who can modify policies
- Separate from Squads member permissions

### 3. Transaction Flow
We wrap Squads instructions with policy validation:

```
User → BORG Program (with embedded Squads) → Validate Policy → Execute Squads Logic
```

### 4. Integration Approach
1. Import `squads_multisig_program` as a dependency
2. Re-export Squads instructions with policy validation wrapper
3. Before executing Squads logic:
   - Load BorgPolicy account
   - Validate against policy constraints
   - If valid, proceed with Squads execution
   - If invalid, return policy violation error

## Implementation Structure

```rust
// In Cargo.toml
[dependencies]
squads-multisig-program = { path = "./vendor/squads-v4/programs/squads_multisig_program" }

// In lib.rs
use squads_multisig_program::{
    state::*,
    instructions::*,
};

// Wrap Squads instructions
pub fn borg_vault_transaction_create(
    ctx: Context<BorgVaultTransactionCreate>,
    args: VaultTransactionCreateArgs,
) -> Result<()> {
    // 1. Load and validate BorgPolicy
    let policy = &ctx.accounts.borg_policy;
    validate_transaction_against_policy(policy, &args)?;
    
    // 2. Call underlying Squads logic
    squads_multisig_program::vault_transaction_create(
        ctx.to_squads_context(),
        args
    )
}
```

## Instruction Handlers

### Policy Management Instructions
- `initialize_borg_policy`: Create and associate policy with multisig
- `update_policy_mode`: Switch between whitelist/blacklist/unrestricted
- `add_policy_item`: Whitelist/blacklist a program or method
- `set_param_constraint`: Add parameter-level validation
- `set_cooldown`: Configure cooldown periods

### Enhanced Squads Instructions (wrapped with validation)
- `borg_multisig_create`: Create multisig with associated policy
- `borg_vault_transaction_create`: Validate and create transaction
- `borg_vault_transaction_execute`: Validate before execution
- `borg_config_transaction_create`: Validate config changes
- All other Squads instructions wrapped similarly

### Implant Instructions (modular extensions)
- `create_grant`: Optimistic grants with spending limits
- `veto_action`: DAO veto mechanism
- `emergency_eject`: Member removal/resignation
- `failsafe_recovery`: Emergency fund recovery

## Key Advantages of Direct Integration

1. **Performance**: No CPI overhead, single program execution
2. **Atomicity**: All validation and execution in one transaction
3. **Cost**: Lower transaction fees without CPI
4. **Compatibility**: Can still interact with existing Squads tools
5. **Control**: Full control over execution flow

## Account Structure

```rust
#[account]
pub struct BorgPolicy {
    pub multisig: Pubkey,
    pub borg_mode: BorgMode,
    pub config_authority: Pubkey,
    pub native_cooldown: u32,
    pub last_native_execution: i64,
    pub legal_agreements: Vec<LegalAgreement>,
    pub bump: u8,
}

#[account]
pub struct PolicyItem {
    pub borg_policy: Pubkey,
    pub program: Pubkey,
    pub enabled: bool,
    pub full_access_or_block: bool,
    pub methods: Vec<MethodConstraint>,
    pub bump: u8,
}
```

## Implementation Priorities

1. **Phase 1: Core Integration**
   - Import Squads as crate
   - Basic policy account structure
   - Wrap critical instructions (create, execute)

2. **Phase 2: Policy Engine**
   - Whitelist/blacklist validation
   - Method signature checking
   - Parameter constraints

3. **Phase 3: Advanced Features**
   - Cooldown periods
   - Spending limits
   - Condition system

4. **Phase 4: Implants**
   - Grant management
   - Veto mechanisms
   - Emergency procedures

## Testing Strategy
- Use LiteSVM for unit tests
- Test Squads functionality remains intact
- Validate policy enforcement
- Test all constraint types
- Ensure proper account validation

## Security Considerations
- All policy checks must happen BEFORE Squads logic
- Validate account ownership and PDA derivation
- Ensure policy cannot be bypassed
- Maintain Squads security guarantees
- Add reentrancy guards where needed

## Development Commands
```bash
# Build the program
./build.sh

# Run tests
cargo test

# Deploy (testnet)
solana program deploy target/deploy/solana_borg.so
```