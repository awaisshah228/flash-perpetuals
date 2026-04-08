#!/usr/bin/env python3
"""
Generate a complete Anchor Rust project from the Flash Trade perpetuals IDL.
"""
import json
import os
import re

IDL_PATH = "/Users/awaisshah228/Documents/flash-proejct/latest-flash-perpetuals-idl.json"
OUT_DIR = "/Users/awaisshah228/Documents/flash-proejct/perpetuals/programs/perpetuals/src"

with open(IDL_PATH) as f:
    idl = json.load(f)

PROGRAM_ID = "FLASH6Lo6h3iasJKWDs2F8TkW2UKf3s15C8PMGuVfgBn"

# ── helpers ──────────────────────────────────────────────────────────────────

def to_snake(name):
    """camelCase / PascalCase → snake_case"""
    s = re.sub(r'([A-Z]+)([A-Z][a-z])', r'\1_\2', name)
    s = re.sub(r'([a-z0-9])([A-Z])', r'\1_\2', s)
    return s.lower()

def to_pascal(name):
    """snake_case → PascalCase"""
    return ''.join(w.capitalize() for w in name.split('_'))

def map_type(t, depth=0):
    """Map IDL type → Rust type string."""
    if isinstance(t, str):
        mapping = {
            'bool': 'bool',
            'u8': 'u8', 'u16': 'u16', 'u32': 'u32', 'u64': 'u64', 'u128': 'u128',
            'i8': 'i8', 'i16': 'i16', 'i32': 'i32', 'i64': 'i64', 'i128': 'i128',
            'f32': 'f32', 'f64': 'f64',
            'string': 'String',
            'publicKey': 'Pubkey',
            'pubkey': 'Pubkey',
            'bytes': 'Vec<u8>',
        }
        return mapping.get(t, t)
    if isinstance(t, dict):
        if 'defined' in t:
            name = t['defined']
            if isinstance(name, dict):
                return name.get('name', 'u8')
            return name
        if 'option' in t:
            inner = map_type(t['option'], depth+1)
            return f'Option<{inner}>'
        if 'vec' in t:
            inner = map_type(t['vec'], depth+1)
            return f'Vec<{inner}>'
        if 'array' in t:
            inner = map_type(t['array'][0], depth+1)
            size = t['array'][1]
            return f'[{inner}; {size}]'
        if 'coption' in t:
            inner = map_type(t['coption'], depth+1)
            return f'Option<{inner}>'
    return 'u8'

# ── collect all types by name ────────────────────────────────────────────────

all_types = {t['name']: t for t in idl.get('types', [])}
account_names = {a['name'] for a in idl.get('accounts', [])}

# ── generate error.rs ────────────────────────────────────────────────────────

def gen_errors():
    lines = [
        "use anchor_lang::prelude::*;",
        "",
        "#[error_code]",
        "pub enum PerpetualsError {",
    ]
    for e in idl.get('errors', []):
        offset = e['code'] - 6000
        msg = e.get('msg', e['name'])
        lines.append(f'    #[msg("{msg}")]')
        lines.append(f"    {e['name']},")
    lines.append("}")
    lines.append("")
    return '\n'.join(lines)

# ── generate state files ─────────────────────────────────────────────────────

def gen_struct_fields(fields):
    out = []
    for f in fields:
        rust_type = map_type(f['type'])
        fname = to_snake(f['name'])
        # avoid Rust keywords
        if fname in ('type', 'self', 'super', 'crate', 'ref', 'move'):
            fname = fname + '_field'
        out.append(f"    pub {fname}: {rust_type},")
    return '\n'.join(out)

def gen_enum_variants(variants):
    out = []
    for i, v in enumerate(variants):
        vname = v['name']
        if i == 0:
            out.append("    #[default]")
        if 'fields' in v and v['fields']:
            if isinstance(v['fields'][0], dict) and 'name' in v['fields'][0]:
                field_strs = []
                for fld in v['fields']:
                    field_strs.append(f"        {to_snake(fld['name'])}: {map_type(fld['type'])},")
                out.append(f"    {vname} {{")
                out.extend(field_strs)
                out.append("    },")
            else:
                types = ', '.join(map_type(ft) for ft in v['fields'])
                out.append(f"    {vname}({types}),")
        else:
            out.append(f"    {vname},")
    return '\n'.join(out)

def gen_type_def(t, is_account=False):
    kind = t['type']['kind']
    name = t['name']
    lines = []

    if kind == 'struct':
        if is_account:
            lines.append("#[account]")
        else:
            lines.append("#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]")
        lines.append(f"pub struct {name} {{")
        lines.append(gen_struct_fields(t['type'].get('fields', [])))
        lines.append("}")
    elif kind == 'enum':
        lines.append("#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default, PartialEq, Eq)]")
        lines.append(f"pub enum {name} {{")
        lines.append(gen_enum_variants(t['type'].get('variants', [])))
        lines.append("}")
    return '\n'.join(lines)

# Categorize types
account_type_defs = []   # types that are accounts
params_type_defs = []    # *Params structs
log_type_defs = []       # *Log structs
state_type_defs = []     # core state structs + enums
other_type_defs = []     # everything else

for tname, tdef in all_types.items():
    code = gen_type_def(tdef, is_account=(tname in account_names))
    if tname in account_names:
        account_type_defs.append(code)
    elif tname.endswith('Params'):
        params_type_defs.append(code)
    elif 'Log' in tname:
        log_type_defs.append(code)
    elif tdef['type']['kind'] == 'enum' or tname in (
        'Custody', 'Pool', 'Position', 'Market', 'Order', 'Multisig', 'Perpetuals',
        'FlpStake', 'TokenStake', 'TokenVault', 'ProtocolVault', 'RebateVault',
        'Referral', 'CustomOracle', 'Whitelist',
        'Fees', 'Assets', 'BorrowRateParams', 'BorrowRateState', 'FeesStats',
        'OracleParams', 'OraclePrice', 'Permissions', 'MarketPermissions',
        'TokenPermissions', 'PricingParams', 'PositionStats', 'StakeStats',
        'CompoundingStats', 'TokenRatios', 'RatioFees', 'VoltageMultiplier',
        'LimitOrder', 'TriggerOrder', 'TriggerQuote', 'InternalPrice',
        'InternalEmaPrice', 'TokenStakeStats', 'WithdrawRequest',
    ):
        state_type_defs.append(code)
    else:
        other_type_defs.append(code)

def write_state_file(filename, sections, extra_imports=""):
    path = os.path.join(OUT_DIR, "state", filename)
    content = f"""use anchor_lang::prelude::*;
{extra_imports}

{chr(10).join(sections)}
"""
    with open(path, 'w') as f:
        f.write(content)

# Write state/mod.rs
state_mod = """pub mod accounts;
pub mod params;
pub mod events;
pub mod types;

pub use accounts::*;
pub use params::*;
pub use events::*;
pub use types::*;
"""

# ── generate instruction contexts ────────────────────────────────────────────

def map_account_type(acc):
    """Map an IDL account entry to an Anchor account field."""
    name = to_snake(acc['name'])
    is_mut = acc.get('isMut', acc.get('writable', False))
    is_signer = acc.get('isSigner', acc.get('signer', False))

    # detect known account types
    atype = acc.get('type', None)

    # Check if it's a program or known system account
    lname = name.lower()
    if lname in ('system_program',):
        return f"    pub system_program: Program<'info, System>,"
    if lname in ('token_program',):
        return f"    pub token_program: Program<'info, Token>,"
    if lname in ('associated_token_program',):
        return f"    /// CHECK: Associated token program\n    pub associated_token_program: UncheckedAccount<'info>,"
    if lname in ('rent',):
        return f"    pub rent: Sysvar<'info, Rent>,"
    if lname in ('token_2022_program', 'token22_program'):
        return f"    /// CHECK: Token 2022 program\n    pub {name}: UncheckedAccount<'info>,"
    if lname in ('event_authority',):
        return f"    /// CHECK: Event authority\n    pub event_authority: UncheckedAccount<'info>,"
    if lname in ('program', 'perpetuals_program'):
        return f"    /// CHECK: Perpetuals program\n    pub {name}: UncheckedAccount<'info>,"

    # For remaining accounts, use UncheckedAccount with appropriate markers
    mut_str = "mut, " if is_mut else ""
    signer_str = "signer, " if is_signer else ""
    constraints = mut_str + signer_str
    if constraints.endswith(", "):
        constraints = constraints[:-2]

    if constraints:
        return f"    /// CHECK: Validated in instruction handler\n    #[account({constraints})]\n    pub {name}: UncheckedAccount<'info>,"
    else:
        return f"    /// CHECK: Validated in instruction handler\n    pub {name}: UncheckedAccount<'info>,"

def gen_instruction_context(ix):
    name = to_pascal(ix['name'])
    accounts = ix.get('accounts', [])

    lines = [
        "#[derive(Accounts)]",
        f"pub struct {name}<'info> {{",
    ]

    for acc in accounts:
        lines.append(map_account_type(acc))
    lines.append("}")
    lines.append("")
    return '\n'.join(lines)

def gen_instruction_handler(ix):
    name = ix['name']
    ctx_name = to_pascal(name)
    args = ix.get('args', [])

    # Build args signature
    arg_strs = []
    for a in args:
        aname = to_snake(a['name'])
        atype = map_type(a['type'])
        arg_strs.append(f"{aname}: {atype}")

    args_sig = ', '.join(arg_strs)
    if args_sig:
        args_sig = ', ' + args_sig

    # Return type from IDL
    returns = ix.get('returns', None)
    if returns and returns != 'null' and returns is not None:
        ret_type = map_type(returns)
        ret_str = f"Result<{ret_type}>"
    else:
        ret_str = "Result<()>"

    return f"""pub fn {name}<'info>(ctx: Context<'_, '_, '_, 'info, {ctx_name}<'info>>{args_sig}) -> {ret_str} {{
    todo!("{name}")
}}
"""

# ── group instructions into categories ───────────────────────────────────────

ix_categories = {
    'admin': [],
    'trading': [],
    'liquidity': [],
    'staking': [],
    'orders': [],
    'queries': [],
    'migration': [],
    'other': [],
}

for ix in idl.get('instructions', []):
    name = ix['name']
    if name.startswith('get_') or name.startswith('refresh_'):
        ix_categories['queries'].append(ix)
    elif name.startswith('migrate_'):
        ix_categories['migration'].append(ix)
    elif any(k in name for k in ['init', 'add_pool', 'remove_pool', 'add_custody', 'remove_custody',
        'add_market', 'remove_market', 'set_admin', 'set_custody_config', 'set_permissions',
        'set_perpetuals', 'set_pool_config', 'set_market_config', 'withdraw_fees', 'withdraw_sol',
        'withdraw_instant', 'set_custom_oracle', 'set_internal', 'set_fee_share',
        'set_protocol_fee', 'set_test_time', 'test_init', 'set_custody_token',
        'set_whitelist', 'create_whitelist', 'create_referral', 'reimburse',
        'rename_flp', 'resize_', 'add_internal_oracle', 'add_custody_token22',
        'set_lp_token', 'set_position_price', 'move_protocol', 'collect_revenue',
        'withdraw_unclaimed', 'withdraw_token', 'settle_rebates', 'collect_rebate',
        'init_rebate', 'init_revenue', 'swap_fee_internal', 'set_token_reward',
        'set_token_stake', 'set_token_vault', 'distribute_token', 'init_token_vault',
    ]):
        ix_categories['admin'].append(ix)
    elif any(k in name for k in ['open_position', 'close_position', 'add_collateral',
        'remove_collateral', 'liquidate', 'swap', 'increase_size', 'decrease_size',
        'force_settle', 'close_and_swap', 'swap_and_open', 'swap_and_add',
        'remove_collateral_and_swap',
    ]):
        ix_categories['trading'].append(ix)
    elif any(k in name for k in ['liquidity', 'compounding', 'compound_fees']):
        ix_categories['liquidity'].append(ix)
    elif any(k in name for k in ['stake', 'unstake', 'deposit_stake', 'deposit_token',
        'collect_stake', 'collect_token_reward',
    ]):
        ix_categories['staking'].append(ix)
    elif any(k in name for k in ['limit_order', 'trigger_order', 'cancel_all_trigger',
        'place_limit', 'place_trigger', 'edit_limit', 'edit_trigger',
        'execute_limit', 'execute_trigger',
    ]):
        ix_categories['orders'].append(ix)
    else:
        ix_categories['other'].append(ix)

# ── write all files ──────────────────────────────────────────────────────────

# state/accounts.rs
write_state_file("accounts.rs", account_type_defs, "use super::*;")

# state/params.rs
write_state_file("params.rs", params_type_defs, "use super::*;")

# state/events.rs (log structs)
write_state_file("events.rs", log_type_defs, "use super::*;")

# state/types.rs (core state + enums + other)
write_state_file("types.rs", state_type_defs + other_type_defs, "use super::*;")

# state/mod.rs
with open(os.path.join(OUT_DIR, "state", "mod.rs"), 'w') as f:
    f.write(state_mod)

# error.rs
with open(os.path.join(OUT_DIR, "error.rs"), 'w') as f:
    f.write(gen_errors())

# instructions - one file per category
ix_mod_lines = []
for cat, ixs in ix_categories.items():
    if not ixs:
        continue
    ix_mod_lines.append(f"pub mod {cat};")
    ix_mod_lines.append(f"pub use {cat}::*;")

    file_lines = [
        "use anchor_lang::prelude::*;",
        "use anchor_spl::token::Token;",
        "",
        "use crate::state::*;",
        "",
    ]

    # contexts
    for ix in ixs:
        file_lines.append(gen_instruction_context(ix))

    # handlers
    for ix in ixs:
        file_lines.append(gen_instruction_handler(ix))

    path = os.path.join(OUT_DIR, "instructions", f"{cat}.rs")
    with open(path, 'w') as f:
        f.write('\n'.join(file_lines))

# instructions/mod.rs
with open(os.path.join(OUT_DIR, "instructions", "mod.rs"), 'w') as f:
    f.write('\n'.join(ix_mod_lines) + '\n')

# lib.rs
lib_lines = [
    "//! Flash Trade Perpetuals - Generated from IDL v15.2.0",
    "",
    "#![allow(clippy::result_large_err)]",
    "#![allow(unused_variables)]",
    "",
    "pub mod error;",
    "pub mod instructions;",
    "pub mod state;",
    "",
    "use anchor_lang::prelude::*;",
    "use instructions::*;",
    "",
    f'declare_id!("{PROGRAM_ID}");',
    "",
    "#[program]",
    "pub mod perpetuals {",
    "    use super::*;",
    "",
]

for ix in idl.get('instructions', []):
    name = ix['name']
    ctx_name = to_pascal(name)
    args = ix.get('args', [])

    arg_decls = []
    arg_passes = []
    for a in args:
        aname = to_snake(a['name'])
        atype = map_type(a['type'])
        arg_decls.append(f"{aname}: {atype}")
        arg_passes.append(aname)

    args_sig = ', '.join(arg_decls)
    if args_sig:
        args_sig = ', ' + args_sig

    args_pass = ', '.join(arg_passes)
    if args_pass:
        args_pass = ', ' + args_pass

    returns = ix.get('returns', None)
    if returns and returns != 'null' and returns is not None:
        ret_type = map_type(returns)
        ret_str = f"Result<{ret_type}>"
    else:
        ret_str = "Result<()>"

    lib_lines.append(f"    pub fn {name}<'info>(")
    lib_lines.append(f"        ctx: Context<'_, '_, '_, 'info, {ctx_name}<'info>>{args_sig},")
    lib_lines.append(f"    ) -> {ret_str} {{")
    lib_lines.append(f"        instructions::{name}(ctx{args_pass})")
    lib_lines.append(f"    }}")
    lib_lines.append("")

lib_lines.append("}")
lib_lines.append("")

with open(os.path.join(OUT_DIR, "lib.rs"), 'w') as f:
    f.write('\n'.join(lib_lines))

# math.rs (placeholder)
with open(os.path.join(OUT_DIR, "math.rs"), 'w') as f:
    f.write("""//! Math utilities for Flash Trade Perpetuals
use anchor_lang::prelude::*;

pub const BPS_DECIMALS: u8 = 4;
pub const BPS_POWER: u128 = 10u128.pow(BPS_DECIMALS as u32);
pub const PRICE_DECIMALS: u8 = 6;
pub const USD_DECIMALS: u8 = 6;
pub const RATE_DECIMALS: u8 = 9;
pub const LP_DECIMALS: u8 = 6;
""")

print(f"Generated project at {OUT_DIR}")
print(f"  - {len(idl.get('instructions', []))} instructions across {len([c for c in ix_categories if ix_categories[c]])} categories")
print(f"  - {len(idl.get('accounts', []))} accounts")
print(f"  - {len(idl.get('types', []))} types")
print(f"  - {len(idl.get('errors', []))} errors")
