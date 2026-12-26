# Astracode 2.0 持续开发进度

## 2026-12-27

- 建立独立 Blood workspace：`core`、`cli`、`desktop`、`tuiapp`，固定 toolchain `0.0.23`。
- 完成核心类型、JSON helper、配置/会话持久化、OpenAI-compatible provider、Agent loop、权限策略、宿主文件/shell/git 工具。
- `blood test core`：12/12 通过。
- `blood check cli`：通过；`blood build cli.main` 成功。
- Linux smoke test 通过：`version --json`、`doctor`、管道输入 `configure`、`models`、`sessions`。
- 当前 CLI 会真实调用 OpenAI-compatible API；尚无 API key，因此真实模型 E2E 未执行。
- 当前限制：CLI 事件在任务完成后重放，不是实时流式输出；Anthropic/Gemini、TUI、桌面、MCP、LSP、PTY、并行工具、压缩、恢复、打包未完成。

下一步：实时 CLI 事件渲染、Anthropic/Gemini 适配器、交互式权限审批、TUI 原型与桌面 UI 原型。

### 本地协议集成验证（2026-12-27）

- 使用 `scripts/mock_openai.py` 作为 OpenAI-compatible SSE 测试服务器（仅测试设施，不是产品功能），CLI 真实执行两轮 Agent：第一轮流式 tool_call，第二轮流式文本。
- 结果：exit code 0；`write_file` 真实写入 `hello from integration`；输出含 `[tool] write_file` 与 `hello done`；token 汇总 `input=30 output=9`；会话 JSON 已持久化。
- 证据保存在 `evidence/cli-integration/`。
- 注意：这是协议级集成测试，不替代真实商业模型 API 验收。


### Anthropic 协议集成验证（2026-12-27）

- 新增 Anthropic Messages adapter：请求序列化、system/tools、tool_result/tool_use 历史转换、SSE text_delta/input_json_delta/thinking_delta、usage/stop_reason。
- `scripts/mock_anthropic.py` 本地协议测试：exit code 0，`write_file` 真实写入 `hello from anthropic`，实时输出 `anthropic done`，token 汇总 `input=32 output=10`。
- 证据在 `evidence/cli-integration-anthropic/`。仍未使用真实 Anthropic API key 验收。


### Gemini 协议集成验证（2026-12-27）

- 新增 Gemini adapter：contents/parts、systemInstruction、functionDeclarations、functionCall/functionResponse、SSE streamGenerateContent、usageMetadata。
- `scripts/mock_gemini.py` 本地协议测试：exit code 0，`write_file` 真实写入 `hello from gemini`，实时输出 `gemini done`，token 汇总 `input=34 output=9`。
- 证据在 `evidence/cli-integration-gemini/`。仍未使用真实 Gemini API key 验收。


### CLI 交互式权限审批验证（2026-12-27）

- 新增 `InteractivePermissions`：写/shell/git 默认询问，支持 once、session、deny；session 选择在当前进程内记忆工具名。
- 通过管道输入 `y` 驱动真实 CLI + OpenAI-compatible 协议服务器：审批提示出现，授权后文件真实写入，流程 exit code 0。
- 证据在 `evidence/cli-permission/`。


### Blood 原生桌面端到端验证（2026-12-27）

- 安装 Linux UI 依赖与 wgpu-native v29.0.1.1；`desktop.main` 原生编译成功（非 Electron/WebView）。
- 桌面 UI 已实现并实际渲染：侧边栏、项目/会话列表、对话工作区、输入框、模型选择、主题切换。
- 使用 OpenAI-compatible 本地协议服务器，在 Linux GUI 中真实输入 `write hello` 并点击 Send；共享核心 Agent 执行 `write_file`，工作区文件内容为 `hello from integration`，UI 显示 `Astracode: hello done` 与 token 汇总。
- 证据：`evidence/desktop-first-ui.png`、`evidence/desktop-composer.png`、`evidence/desktop-agent-run.png`。
- 当前桌面限制：Agent 同步执行会阻塞 UI；没有实时增量渲染；权限策略是桌面 auto（允许写/git、shell 仍需审批但尚无 GUI 审批面板）；视觉仍需多轮打磨。


### TUI 跨线程流式端到端验证（2026-12-27）

- 新 `tuiapp` 使用 Blood `pkg/tui` 实现全屏终端 UI：状态栏、项目侧栏、会话区、底部多行 composer、key hints。
- 采用请求 Channel + UI Channel + terminal wake 的 actor 架构；Agent 在后台任务运行，UI 不被阻塞，文本 delta、工具开始/结束、权限事件持续进入界面。
- 在 Konsole 中真实输入 `write hello`，本地 OpenAI-compatible 协议服务器驱动共享核心；`write_file` 成功写入工作区，界面展示工具事件、最终回答和 token 统计。
- 证据：`evidence/tui-initial.png`、`evidence/tui-agent-run.png`。
- 已按 OpenCode 参考加入首轮体验增强方向：多行 composer、运行 spinner、工具时间线；后续继续实现三阶段权限审批、diff 视图、命令面板和更丰富的 motion/状态反馈。


### 桌面异步流式与真实权限审批验证（2026-12-27）

- 桌面端改为请求 Channel + 后台 Agent worker + UI Channel + timer pump 的 actor 架构；发送后 UI 保持可交互，工具事件与最终答复异步进入界面。
- 桌面/TUI 共享多轮对话历史结构，Agent 完成后保存会话 JSON；桌面端已验证真实写入与持久化。
- 新增 `core.ChannelPermissions`：Agent worker 通过权限请求 Channel 阻塞等待 UI 决策；支持 Allow once / Always allow（session 记忆）/ Reject。
- Linux GUI 实测：输入 `write hello` 后出现原生权限审批卡，展示工具名与参数；点击 Allow once 后 `write_file` 真实写入 `/tmp/astra-perm-test/hello.txt`，UI 显示工具完成、最终答复和 token 统计。
- 证据：`evidence/desktop-permission-prompt.png`、`evidence/desktop-permission-approved.png`。
- 验证：`blood test core` 16/16、`blood test tuiapp` 1/1、`blood check desktop`、`blood check cli` 通过。
- 当前限制：TUI 权限审批尚未接入 ChannelPermissions；桌面权限卡还不是完全 Codex/OpenCode 式 modal，reject 反馈理由输入、diff 审查和终端面板仍未实现。


### TUI 权限审批与多轮会话验证（2026-12-27）

- TUI 已接入与桌面端相同的 `ChannelPermissions`：权限请求桥接 worker 将请求转为 UI 消息并唤醒终端；底部出现 OpenCode 风格三段审批区 `[y] allow once / [a] always allow / [n] reject`。
- Linux Konsole 实测：输入 `write hello` 后审批区真实出现，按 `y` 后 `write_file` 成功，界面继续流式显示最终答复和 token 统计。
- 同一会话继续输入 `write again`：mock 协议服务器因收到首轮 tool 结果直接返回文本，证明多轮历史已随请求发送；保存的 session JSON 含 6 条消息和两个用户 prompt（`write hello`、`write again`）。
- 证据：`evidence/tui-permission-prompt.png`、`evidence/tui-multiturn.png`。
- 注意：TUI 审批区当前是键盘快捷键面板，尚缺 rejection feedback 输入框、细粒度规则展示和鼠标操作。


### 桌面会话恢复与模型切换修正（2026-12-27）

- 桌面启动时加载当前 workspace 的持久化会话索引与内容缓存；侧边栏会话可点击，点击后重建用户/助手/工具消息视图、恢复 `history`、会话 id 和模型，后续 prompt 会携带恢复后的上下文。
- Linux GUI 实测：点击 `/tmp/astra-perm-test` 下的既有会话后，桌面正确显示 `write hello`、工具结果和最终回答。证据：`evidence/desktop-session-restored.png`。
- 模型选择器现在会把选择项映射到配置中的真实后端 model id；跨供应商动态路由仍未完成，当前切换只在同一 provider 或兼容 endpoint 下视为有效。


### Diff 审查面板落地（2026-12-27）

- 引入 Blood 官方 `pkg/diff`；`write_file` 与 `replace_in_file` 现在生成真实 unified diff，并作为结构化 JSON 的 `diff` 字段随工具结果进入会话历史。
- CLI 协议集成实测：工具结果包含 `--- a/hello.txt` / `+++ b/hello.txt` / `@@` / `+hello from integration`，文件仍真实写入；`blood test core` 16/16 通过。
- 桌面端新增 Diff review 面板，工具完成后展示补丁；TUI 也展示 diff 区。两端已改为按行着色：新增绿色、删除红色、hunk range 蓝色、上下文弱化。
- Linux GUI 实测证据：`evidence/desktop-diff-panel.png`。
- 当前限制：diff 面板还不是并排/内联可折叠代码审查器，也没有逐 hunk approve/reject；工具结果中的 diff 是审查数据基础。


### Patch 工具、供应商重试与费用估算（2026-12-27）

- 新增 `apply_patch` 宿主工具：统一 diff patch 在 workspace 约束内应用到单个 UTF-8 文件；失败会返回“does not apply cleanly”，成功后仍输出真实 diff。核心测试用 `diff.format_unified` 生成补丁并完成往返验证。
- Agent loop 新增 retryable provider error 自动重试（默认最多 2 次重试），并发出 `Retrying` 事件；CLI 会实时显示 retry 行。`FlakyTestProvider` 测试证明 500/retryable 首次失败后第二次恢复成功。
- `AgentRunOptions` 增加 input/output cost per million；CLI/Desktop/TUI 从启用的 model 配置传递费率，token 汇总在非零费率下包含 `cost_usd`。核心测试覆盖费用估算。
- 验证：`blood test core` 17/17、`blood test tuiapp` 1/1、`blood check cli/desktop` 通过。


### 动态 BYOK Provider Router、协作取消与 UI Motion（2026-12-27）

- 新增 `RouterProvider`：每次 completion 按 model registry 动态选择 OpenAI / Anthropic / Gemini / OpenAI-compatible provider，不再受启动时 provider 绑定；`ensure_model_route` 支持环境变量 fallback provider 的内存注册，`resolve_config_api_keys` 在 UI/进程主线程预解析 env key，避免 worker 持有非 shareable `std.sys.Env`。
- CLI/Desktop/TUI 均已切换到共享 RouterProvider。`astracode --model anthropic-test` 与 `--model gemini-test` 在本地协议 mock 上真实完成跨 provider 路由、工具调用和文件写入；OpenAI-compatible 回归也通过。证据在 `evidence/router-openai/`、`evidence/router-anthropic/`、`evidence/router-gemini/`。
- 核心新增协作式取消：`run_agent_with_cancel` 在 turn/tool 安全点消费取消 key；取消发生在权限等待中时，Desktop/TUI 会自动拒绝挂起权限以解除 worker 阻塞。这是真实协作取消，但尚不能中断已经处于内核/网络读写中的单个 HTTP 或工具调用。
- Desktop 增加运行活动胶囊（Braille spinner + accent pulse）、Cancel 按钮、动画 diff 面板高度、动画 permission 面板高度、动画 Settings 侧边面板；Settings 面板现在展示 model、permission mode、session/workspace 的真实状态。视觉证据：`evidence/desktop-settings-panel.png`、`evidence/desktop-running-cancel-ui.png`、`evidence/desktop-cancelled-run.png`。
- 实测 Desktop：输入 slow prompt → activity/cancel UI 出现 → Cancel → 挂起权限被自动拒绝 → agent 以 cancelled 结束，未写入文件。
- 验证：`blood test core` 19/19、`blood test tuiapp` 1/1、`blood check cli/tuiapp/desktop` 通过。


### 项目指令、Skills、Steering 与上下文压缩（2026-12-27）

- 新增项目指令加载器：按用户 rules → 文件系统 root 到 workspace 的顺序读取 `Agents.md`/`Claude.md`/`CLAUDE.md`/`CLAUDE.local.md`/`AGENT.md`/`AGENTS.md` 与 `.astra`/`.agents`/`.claude`/`.cursor` rules，越深层越靠后，随后注入共享 system prompt。
- 新增 Skills 系统首版：扫描 project/user `.astra/skills`、`.agents/skills`、commands 与 Claude/Cursor 兼容目录，解析 SKILL.md/frontmatter，项目作用域优先；Agent 工具新增 `list_skills` 与 `use_skill`，模型可真实读取技能全文。CLI/Desktop/TUI 改用 `ConfiguredHostTools` 并传入配置根。
- Desktop/TUI 运行中输入不再静默排队，而是通过 steer channel 在安全点作为新的 user message 加入；核心事件 `UserSteered` 已在 CLI/UI 时间线显示。
- 新增近似 token 统计与自动上下文压缩：超过模型 context window 的 80% 时先调用当前 provider 生成压缩状态，保留原始目标和压缩摘要，并发出 `ContextCompacted` 事件；压缩失败不会丢失会话。CLI/Desktop/TUI 已按模型 `context_window` 接线。
- 验证：`blood test core` 26/26、`blood test tuiapp` 1/1、`blood check cli/tuiapp/desktop` 全部通过。
- 当前限制：skills 尚不支持插件命名空间/精细 allowed-tools 执行约束；压缩 token 是近似估算；steering 尚未做 GUI 实测。


### models.dev、模型/供应商管理、会话命令与桌面视觉增强（2026-12-27）

- 新增 models.dev catalog 同步：`astracode sync-models openai` 通过 Blood HTTP/TLS 客户端真实下载 `https://models.dev/api.json`，缓存 7.2MB 原文并导入 tool-capable、非 deprecated 模型；首次 OpenAI 实测 imported=26、unsupported=15。模型 id、display name、context window、input/output cost、reasoning 均进入配置。证据：`evidence/modelsdev-sync/`。
- CLI 新增 `providers` 列表/add/remove、`models use/remove/add`、增强版 models 元数据列表、`inspect [--json]`、`usage`、`export` 与 `--resume`；`remove_provider` 会同时移除关联模型并清空失效默认模型。证据：`evidence/cli-management/`。
- CLI `--resume` 会加载持久化消息继续同一会话，并累计历史 usage；这是真实会话恢复而非重新开场。
- Desktop 视觉/交互增强：用户消息改为右侧实心气泡，assistant/tool/error/system 消息有类型 badge、状态色与卡片层级；session 列表显示标题并高亮当前项；welcome 增加 Inspect repo / Run tests / Implement feature 快捷 chips；Settings 文案修正为动态 router；Enter 可直接发送。
- GUI 实测：点击 Inspect repo chip 会填入完整 prompt，按 Enter 后真实启动 Agent，运行胶囊、用户气泡、Tool running 卡片、权限卡和 Steer/Cancel 控件同屏出现。证据：`evidence/desktop-rich-welcome.png`、`evidence/desktop-quick-action.png`、`evidence/desktop-enter-running.png`。
- Steering GUI 实测：slow run 中输入 `steered note` 并点击 Steer，第二次 provider 请求的用户文本为 `slow write hello steered note`，权限批准后文件真实写入。证据：`evidence/desktop-steering/`。
- 验证：`blood test core` 27/27、`blood test tuiapp` 1/1、`blood check cli/tuiapp/desktop` 全部通过。
- 当前限制：models.dev Anthropic/Google sync 尚未实测；usage/export 仅 CLI 基础形态；桌面模型/供应商管理页、交互式 PTY 终端仍未完成。


### 子 Agent 与并行只读工具调用（2026-12-27）

- 新增 `spawn_agent` 工具：父 Agent 可启动有界子 Agent；子 Agent 使用当前动态 provider router、权限 broker、项目指令和宿主工具，独立执行消息/turns/token usage，并把最终文本、轮数、消息数作为结构化 JSON 返回。深度受限，嵌套递归编排明确拒绝。
- 新增 `parallel_tools` 工具：最多 8 个 `read_file`/`list_dir`/`search_files`/`list_skills` 只读调用经 `std.tasks.for_n_bounded` 真实并发执行，按原顺序合并结果；mutating/shell/git/subagent 仍走串行权限路径。
- 单元验证：MemFs 下 subagent 完整运行并返回 `subagent done`；parallel read_file 保序包含两个文件内容。核心 29/29 通过。
- CLI+OpenAI-compatible 协议集成：mock 真实发起 `parallel_tools` 后，session 工具结果包含 `seed` 文件内容和目录列表；`spawn_agent` 后返回 `final_text=hello done`、`turns=2`、`messages=4`。证据：`evidence/parallel-subagent/`。
- 当前限制：这只是显式工具形式的并行/委派，尚不会在模型一次返回多个工具调用时自动并行；子 Agent 不能并行 fan-out，也不能继续递归 spawn。

- 安全审计第一阶段：ConfiguredHostTools 对宿主工具成功/失败调用写入 `$ASTRACODE_HOME/audit.jsonl`；`parallel_tools` 内部只读子调用也逐条记录。审计只保留参数长度与 FNV-1a 摘要，避免把写入内容、shell 命令或密钥复制进日志。核心仍为 29/29 通过，CLI/Desktop/TUI 均 check 通过。


### Streamable HTTP MCP 第一阶段（2026-12-27）

- 新增 `McpServerConfig`、CLI `mcp list/add/remove`、Agent 工具 `mcp_list_servers`/`mcp_list_tools`/`mcp_call_tool`。
- MCP 传输为真实 Streamable HTTP JSON-RPC：initialize → notifications/initialized → tools/list 或 tools/call；支持 `mcp-session-id` 传播、JSON 或一次性 SSE `data:` 响应、响应大小上限、可选 bearer token 环境变量。
- 真实本地 MCP mock 集成验证：`tools/list` 返回 echo 工具 schema；`tools/call` 请求体包含 `name=echo` 与嵌套 arguments，响应为 `echo:hello mcp`。证据：`evidence/mcp-http/`。
- 限制明确：stdio MCP 尚不支持；每次工具调用是短生命周期 HTTP MCP 交换而非持久连接；MCP 工具尚未自动展开为 `server__tool` 命名空间，也没有独立权限策略。
- 回归：core 30/30，CLI/Desktop/TUI check 全部通过。

- 会话管理补强：CLI `sessions fork SESSION [NEW_ID]` 真实复制完整消息与 usage；`sessions rewind SESSION KEEP` 截断消息前自动创建 `*-backup-*` 会话。已用 `/tmp/astra-mcp-test` 真实 session 验证，证据 `evidence/session-management/`。限制：rewind 后 total_usage 仍保留历史累计，尚不能按消息精确重算。


### 全局命令 Hooks 第一阶段（2026-12-27）

- 实现 `$ASTRACODE_HOME/hooks/*.json` 中的 command hooks 发现与执行，兼容核心 `{hooks:{PreToolUse/PostToolUse:[{matcher,hooks:[...] }]}}` 结构。
- PreToolUse 支持 exit 2 或 stdout JSON `{"decision":"block","reason":"..."}` 阻断工具；阻断写入隐私保护审计日志 `hook-denied`。
- PostToolUse 支持 `additionalContext` 追加给模型可见结果。
- 真实 CLI 集成验证：write_file hook 返回 `writes disabled by test hook`，目标文件未创建，audit 记录只有参数长度/hash。证据 `evidence/hooks/`。
- 明确限制：项目 hooks 尚未自动信任执行；HTTP hooks、全生命周期事件、regex、updatedInput、hook UI 与插件系统未完成。
- 回归：core 32/32，CLI/Desktop/TUI check 通过。

- Web 能力第一阶段：新增权限/审计边界内的 `web_fetch` 工具，支持 http/https、响应大小与字符截断、status/content-type 元数据。真实 localhost HTTP 集成返回 `hello web fetch integration`，证据 `evidence/web-fetch/`。通用 web_search 仍未实现。

- Linux 发行包第一阶段：新增 `packaging/linux/build-deb.sh`，真实生成 `astracode_0.1.0_amd64.deb`，内含 CLI/TUI/desktop、`wgpu_native`、桌面入口和 launcher。已用 `dpkg-deb -x` 解包验证 `astracode version` 与 desktop 对 bundled wgpu 的动态链接；证据和 SHA256 在 `evidence/packaging/`。AppImage、MSI/EXE、DMG 未完成。

### 恢复点（2026-12-27 21:02 CST）

- 最近本地提交（尚未 push，因系统要求暂停 PR CI 重试直到用户回复）：`75549d9c` hooks、`6e083936` web_fetch、`af793712` performance doc、`c8f32301` Linux DEB packaging。分支领先 origin 4 个提交。
- 最新回归：core 32/32，CLI/Desktop/TUI `blood check` 全通过。
- PR #19 已开但只推到 `875ff755`；本地还有上述 4 个提交未进入 PR。恢复后应先根据用户/系统状态决定是否 push。
- CI 状态：macOS Blood job 曾通过；Windows path 单测和 Linux wgpu 头文件路径问题已修复但尚未看到修复后全绿；最新 Linux 失败是 raw.githubusercontent 503 外部故障。原 Rust cargo audit heapless failure 与 Blood rewrite 无关。
- Blueprint 已被用户接受并保存到 Devin settings（Blood/wgpu/Linux native build environment）。

- CLI 兼容性小步补齐：`astracode completions bash|zsh|fish` 现在输出真实静态补全脚本，覆盖原版主要命令名；尚未做动态子命令/flag 级补全。
