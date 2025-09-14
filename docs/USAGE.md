# 使用文档

## 项目名称

New Pump 2

## 目录

1. [简介](#简介)
2. [安装](#安装)
   - [前提条件](#前提条件)
   - [克隆仓库](#克隆仓库)
   - [安装依赖](#安装依赖)
   - [编译](#编译)
3. [生成所需密钥对](#生成所需密钥对)
4. [初始化 program 配置](#初始化-program-配置)
5. [更新 program 配置](#更新-program-配置)
6. [添加 quote 代币](#添加-quote-代币)
7. [更新 quote 代币信息](#更新-quote-代币信息)
8. [创建代币](#创建代币)
9. [买](#买)
10. [卖](#卖)
11. [允许发射](#允许发射)
12. [提取流动性](#提取流动性)
13. [收取创建代币的费用](#收取创建代币的费用)
14. [收取交易的费用](#收取交易的费用)
15. [在 Raydium 上添加流动性及销毁 LP 代币](#在-raydium-上添加流动性及销毁-lp-代币)

## 简介

New Pump 2 是一个基于 Solana 区块链的项目，是基于 New Pump 第一个版本的提升，旨在通过智能合约和流动性池实现代币的创建、买卖和管理。本文档详细介绍了该项目的安装、配置和使用方法。

## 安装

### 前提条件

- **Node.js v18.x.x**
  - 仅支持 Node.js 18 版本及其子版本，19 或更高版本运行可能有问题。
  - 检查版本：`node -v`
  - 安装指定版本：
    ```sh
    # 使用 nvm（Node Version Manager）来安装特定版本
    nvm install 18
    nvm use 18
    ```
  - 安装链接：[Node.js](https://nodejs.org/en/download/package-manager)

- **Solana CLI**
  - 检查版本：`solana --version`
  - 安装命令：
    ```sh
    sh -c "$(curl -sSfL https://release.solana.com/v1.18.14/install)"
    ```
  - 安装链接：[Solana CLI](https://docs.solanalabs.com/cli/install)

- **Anchor v0.29.0**
  - 检查版本：`anchor --version`
  - 安装命令：
    ```sh
    cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
    avm install 0.29.0
    ```
  - 安装链接：[Anchor](https://www.anchor-lang.com/docs/installation)

### 克隆仓库

```sh
git clone git@github.com:HelloWorldDev/newpump2.git
cd newpump2
```

### 安装依赖

```sh
npm install
# 或者
pnpm install
```

### 编译

```sh
anchor build
```

## 生成所需密钥对

```sh
pnpm run generate-keys
```

密钥对及其用途：

1. `admin.json` 用于初始化和更新 program 配置，添加和更新 quote 代币，提取费用。
2. `platform.json` 用于将 bonding curve 中的流动性提取并注入到 Raydium 中，admin 和 platform 可以为同一个密钥对。
3. `user.json` 为一个用户实例。
4. `acceptor.json` 是接收费用的钱包，用于将 program 中收到的费用转移到该钱包中。

根据需要生成新的 program id，在项目目录下运行：

```sh
pnpm run new-programid
```

获取到新的 program id 后，需要更新 [`new-pump-2-ft.ts`](../tests/new-pump-2-ft.ts) 中常量 `PROGRAM_ID`。

## 初始化 program 配置

```ts
interface InitializeConfigArgs {
  platform: PublicKey;
  baseMinSupply: BN;
  baseMaxSupply: BN;
  createFee: BN;
}
export function initializeConfigIx(
  program: Program<NewPump2>,
  admin: PublicKey,
  args: InitializeConfigArgs
): Promise<TransactionInstruction> {
    ...
}
```

参数说明：

- `platform`：平台公钥，用于执行 program 的业务逻辑。
- `baseMinSupply` 和 `baseMaxSupply`：代币发行的最小供应量和最大供应量，传参时需要乘以 10^6（默认代币的 decimals 是 6）。
- `createFee`：创建代币的费用，单位为 SOL。
- `admin`：管理员公钥，拥有 program 的最高权限。

## 更新 program 配置

```ts
interface UpdateConfigArgs {
  param: number;
  value: BN;
}
export function updateConfigIx(
  program: Program<NewPump2>,
  admin: PublicKey,
  args: UpdateConfigArgs,
  newAdmin?: PublicKey,
  newPlatform?: PublicKey
): Promise<TransactionInstruction> {
    ...
}
```

参数说明：

- `param` 和 `value`：`param` 为更新 program 配置的选项，`value` 为具体数值。
  - `param = 0`：更新管理员账户，新的管理员地址将为 `newAdmin`，`value` 可为任意值。
  - `param = 1`：更新平台账户，新的平台地址为 `newPlatform`，`value` 可为任意值。
  - `param = 2`：更新代币发行量的最小值 `baseMinSupply`，`value` 为新的最小值。
  - `param = 3`：更新代币发行量的最大值 `baseMaxSupply`，`value` 为新的最大值。
  - `param = 4`：更新创建代币的费用 `createFee`，`value` 为新的费用。
  - `param` 为其他值时交易将会失败。
- `admin`：管理员公钥。
- `newAdmin`：新的管理员公钥，当需要更新管理员时传入。
- `newPlatform`：新的平台公钥，当需要更新平台账户时传入。

## 添加 quote 代币

```ts
export function addQuoteTokenIx(
  program: Program<NewPump2>,
  admin: PublicKey,
  quoteMint: PublicKey,
  args: AddQuoteTokenArgs
): Promise<TransactionInstruction> {
    ...
}
```

参数说明：

- `admin`：管理员公钥，添加 quote 代币需要管理员的签名。
- `quoteMint`：所需添加的 quote 代币的 mint 账户。

## 更新 quote 代币信息

```ts
interface UpdateQuoteTokenArgs {
  param: number;
  value: BN;
}
export function updateQuoteTokenIx(
  program: Program<NewPump2>,
  admin: PublicKey,
  quoteMint: PublicKey,
  args: UpdateQuoteTokenArgs
): Promise<TransactionInstruction> {
    ...
}
```

参数说明：

- `param` 和 `value`：`param` 为更新 quote 信息的选项，`value` 为具体数值。
  - `param = 0`：删除该 quote 代币，用户将无法使用此代币作为 quote 代币，但已存在的交易对仍可在 bonding curve 中交易，`value` 可为任意值。
  - `param` 为其他值时交易将会失败。

## 创建代币

```ts
interface CreateArgs {
  name: string;
  symbol: string;
  uri: string;
  supply: BN;
  target: BN;
  initVirtualQuoteReserves: BN;
  initVirtualBaseReserves: BN;
  feeBps: BN;
}
export function createIx(
  program: Program<NewPump2>,
  user: PublicKey,
  quoteMint: PublicKey,
  baseMint: PublicKey,
  args: CreateArgs
): Promise<TransactionInstruction> {
    ...
}
```

参数说明：

- `name`、`symbol` 和 `uri`：代币的基本信息。
- `supply`：代币的供应量，受 `baseMinSupply` 和 `baseMaxSupply` 约束。
- `target`：quote 代币在 bonding curve 中所需的数量。
- `initVirtualQuoteReserves` 和 `initVirtualBaseReserves`：组成 bonding curve 恒积公式的初始值。
- `feeBps`：每次交易的手续费，单位为 bps（1% 到 50%）。
- `user`：创建代币的用户公钥。
- `quoteMint`：quote 代币的 mint 地址，需为合法添加的 quote 代币。
- `baseMint`：base 代币的 mint 地址。

## 买

```ts
interface BuyArgs {
  quoteCost: BN;
  minBaseAmount: BN;
}
export function buyIx(
  program: Program<NewPump2>,
  user: PublicKey,
  quoteMint: PublicKey,
  baseMint: PublicKey,
  args: BuyArgs
): Promise<TransactionInstruction> {
    ...
}
```

参数说明：

- `quoteCost`：花费的 quote 代币数量。
- `minBaseAmount`：最少获取的 base 代币数量，以计算是否超过滑点。

- `user`：买入用户的公钥。
- `quoteMint` 和 `baseMint`：quote 代币和 base 代币的 mint 地址。

## 卖

```ts
interface SellArgs {
  baseCost: BN;
  minQuoteAmount: BN;
}
export function sellIx(
  program: Program<NewPump2>,
  user: PublicKey,
  quoteMint: PublicKey,
  baseMint: PublicKey,
  args: SellArgs
): Promise<TransactionInstruction> {
    ...
}
```

参数说明：

- `baseCost`：花费的 base 代币数量。
- `minQuoteAmount`：最少获取的 quote 代币数量，以计算是否超过滑点。
- `user`：卖出用户的公钥。
- `quoteMint` 和 `baseMint`：quote 代币和 base 代币的 mint 地址。

## 允许发射

```ts
export function permitIx(
  program: Program<NewPump2>,
  user: PublicKey,
  quoteMint: PublicKey,
  baseMint: PublicKey
): Promise<TransactionInstruction> {
    ...
}
```

**代币的创建者**可以随时设置是否发射，无论是否达到目标值。如果在达到目标值之前发射，代币的买卖将会停止；如果已达到或超过目标值，发射后代币的买卖将立刻停止。

参数说明：

- `user`：base 代币的创建者。
- `quoteMint` 和 `baseMint`：quote 代币和 base 代币的 mint 地址。

## 提取流动性

```ts
export function withdrawIx(
  program: Program<NewPump2>,
  platform: PublicKey,
  quoteMint: PublicKey,
  baseMint: PublicKey
): Promise<TransactionInstruction> {
    ...
}
```

参数说明：

- `platform`：平台账户的公钥，需要与 program 配置的平台账户相匹配。
- `quoteMint` 和 `baseMint`：quote 代币和 base 代币的 mint 地址。

## 收取创建代币的费用

```ts
export function collectCreateFeeIx(
  program: Program<NewPump2>,
  admin: PublicKey,
  acceptor: PublicKey,
  collectAmount: BN
): Promise<TransactionInstruction> {
    ...
}
```

创建代币需要收取原生 SOL 作为手续费。

参数说明：

- `admin`：管理员账户，需要管理员账户的签名。
- `acceptor`：接收手续费的账户，可以为任意接收者。
- `collectAmount`：收集手续费的数量，需少于合约收取的手续费总量。

## 收取交易的费用

```ts
export function collectTradeFeeIx(
  program: Program<NewPump2>,
  admin: PublicKey,
  acceptor: PublicKey,
  quoteMint: PublicKey,
  collectAmount: BN
): Promise<TransactionInstruction> {
    ...
}
```

交易手续费基于 SPL-Token 标准，因此需要额外指令来收取。

参数说明：

- `admin`：管理员账户，需要管理员账户的签名。
- `acceptor`：接收手续费的账户，可以为任意接收者，需要接收者的签名。
- `quoteMint`：quote 代币的 mint 账户，需为合法添加的代币。
- `collectAmount`：收集手续费的数量，根据 `quoteMint` 的 decimals 进行传参。

## 在 Raydium 上添加流动性及销毁 LP 代币

### 添加流动性

```ts
export async function createLiquidityOnRaydiumIxs(
  raydiumCpSwapProgram: anchor.Program<RaydiumCpSwap>,
  connection: Connection,
  platform: PublicKey,
  quoteMint: PublicKey,
  baseMint: PublicKey,
  quoteAmount: BN
): Promise<{ ixs: TransactionInstruction[][]; lpMint: PublicKey }> {
    ...
}
```

获取添加流动性的指令，先检查 `baseMint` 是否在 Raydium cp swap 上创建过池子。如果没有创建过，则返回创建流动性池的指令；如果有创建过，则返回在 Raydium amm 上创建流动性的指令。

参数说明：

- `raydiumCpSwapProgram`：Raydium cp swap 合约的 program 实例，相关配置在 [new-pump-2.ts](../tests/new-pump-2.ts) 中有示例。
- `connection`：Solana 集群网络连接。
- `platform`：平台账户，需其签名来发起创建流动性池的指令。
- `quoteMint` 和 `baseMint`：quote 代币和 base 代币的 mint 地址。
- `quoteAmount`：添加流动性所需的 quote 代币数量，根据 target 计算后传入。
- 返回值：指令数组 `ixs` 和 LP mint 地址 `lpMint`。

```ts
if (ixs.length == 1) {
  const sig = await sendAndConfirmOptimalTransaction({
    connection,
    ixs: ixs[0],
    payer: platform,
  });
  console.log(`Deposit liquidity on raydium: ${sig}`);
} else {
  const marketSigs1 = await sendAndConfirmOptimalTransaction({
    connection,
    ixs: ixs[0],
    payer: platform,
  });
  const marketSigs2 = await sendAndConfirmOptimalTransaction({
    connection,
    ixs: ixs[1],
    payer: platform,
  });
  const sig = await sendAndConfirmOptimalTransaction({
    connection,
    ixs: ixs[2],
    payer: platform,
  });
  console.log(
    `Deposit liquidity on raydium: \n${marketSigs1} \n${marketSigs2} \n${sig}`
  );
}
```

获取到指令后，根据返回的指令情况区分发送交易。

### 销毁 LP 代币

```ts
export async function burnAndCloseLpTokenIxs(
  connection: Connection,
  platform: PublicKey,
  lpMint: PublicKey
): Promise<TransactionInstruction[]> {
    ...
}
```

参数说明：

- `connection`：Solana 集群网络连接。
- `platform`：平台账户地址。
- `lpMint`：LP 代币的 mint 地址，可以根据 `createLiquidityOnRaydiumIxs` 的返回结果传入。