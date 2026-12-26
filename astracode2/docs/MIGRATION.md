# Astracode 2.0 功能迁移与验收清单

状态标记：`done` 已有真实实现并通过当前自动测试；`partial` 已有实现但能力/验证不完整；`todo` 未实现；`blocked` 存在外部技术阻塞。

## 核心 Agent 与运行时

- [x] done 共享核心类型：供应商、模型、消息、工具、用量、会话、权限、Agent 事件
- [x] done 事件驱动 Agent 循环（多轮、工具调用、权限决策、错误消息、用量累计）
- [x] done 流式文本事件通道（核心）
- [ ] partial 推理摘要事件（已定义并由 OpenAI-compatible delta 解析，尚未全协议验证）
- [ ] partial 任务取消（turn/tool 安全点协作取消与 Desktop/TUI 取消 UI 已实测；无法中断单个阻塞 HTTP/工具调用）
- [x] partial 追加指令 / steer（Desktop/TUI 运行中输入会经 steer channel 在安全点加入对话；CLI 单轮模式尚无交互 steer）
- [ ] partial 自动重试与错误恢复策略（retryable provider error 自动重试已测试；更完整分类/退避待实现）
- [x] partial 并行工具调用（`parallel_tools` 可并发执行最多 8 个只读文件/search/list 查询并保序合并；自动调度模型返回的多个 mutating tool calls 待实现）
- [x] partial 子 Agent 编排（`spawn_agent` 以有界深度真实运行子 Agent、独立消息/usage/turns 并返回最终文本；并行子 Agent 与嵌套递归编排待实现）
- [ ] todo 长时间后台任务
- [ ] todo 计划模式
- [x] partial 上下文压缩、Token 统计、费用估算（近似 token 统计、阈值压缩、压缩事件与费率成本已实现并单测；精确 tokenizer 与模型-specific 策略待实现）
- [x] done 会话 JSON 持久化保存/读取/列表
- [x] partial 会话恢复（Desktop 可点击恢复；CLI `--resume` 可继续持久化会话；`export` Markdown 已实现；fork/rewind/share 待实现）

## 模型生态与 BYOK

- [x] done 供应商与模型独立配置结构
- [x] done OpenAI-compatible chat/completions 请求生成与非流式响应解析
- [x] done OpenAI-compatible SSE 流式增量、工具调用增量、usage 解析
- [x] done API key 环境变量解析，不把密钥打印到输出
- [x] done models 配置管理与默认模型
- [x] done Anthropic Messages 适配器（请求、非流式、SSE 文本/工具调用增量；本地协议集成通过）
- [x] done Gemini generateContent/streamGenerateContent 适配器（文本与 functionCall；本地协议集成通过）
- [x] partial models.dev 目录同步与本地缓存（CLI `sync-models` 已真实下载 api.json、缓存并导入 OpenAI 工具模型；Anthropic/Google 路径已实现但尚未逐 provider 实测）
- [x] partial 自定义供应商/模型删除、切换 UI/命令（CLI providers/models add/remove/use 与 models.dev 元数据已实现；Desktop 选择器映射真实 model id；完整图形化管理页待实现）
- [ ] todo 安全凭据存储（OS keychain 或加密存储）

## 工具与工作区

- [x] done workspace 路径约束，拒绝越界路径
- [x] done read_file / write_file / replace_in_file / list_dir / search_files
- [x] done shell（超时、stdout、stderr、exit code）
- [x] done git 参数执行
- [x] partial 通用 patch/diff（write/replace/apply_patch 真实实现并有 unified diff；Desktop/TUI 彩色审查面板；逐 hunk 审批待实现）
- [ ] todo LSP 集成
- [ ] todo 集成终端/PTY
- [ ] todo 文件监听
- [ ] todo 工作区/多项目管理
- [ ] todo worktree 管理
- [x] partial MCP 客户端/服务器管理（streamable HTTP MCP initialize/initialized/tools/list/tools/call 已真实联通；CLI 可 `mcp list/add/remove`；stdio MCP、持久会话、自动工具命名空间/权限隔离待实现）
- [x] partial Skills、项目指令（项目/用户规则加载并注入 system prompt；`.astra`/`.agents`/Claude/Cursor skill 发现与 `list_skills`/`use_skill` 工具已实现；plugins/hooks 待实现）

## 权限、安全与审计

- [x] done 权限策略层：readonly/default/auto/always-approve、allow/deny 列表
- [x] done 默认只读工具自动允许，写操作默认需要审批
- [x] partial 交互式审批（CLI once/session/deny；Desktop/TUI Allow once/Always/Reject 已实测；rejection feedback 与细粒度规则待实现）
- [x] partial 审批会话记忆（Desktop/ChannelPermissions 按工具名记忆 Always；细粒度路径/命令规则待实现）
- [ ] todo 沙箱隔离
- [x] partial 操作审计日志（宿主工具调用写入 `audit.jsonl`，记录时间、workspace、工具、结果、参数长度及 FNV 摘要，不复制可能含密钥的参数正文；权限审批细节与统一安全审计 UI 待实现）
- [ ] todo 密钥零化与系统凭据后端

## CLI / TUI / 桌面

- [x] done CLI 可执行程序骨架与真实核心连接
- [x] done CLI：version/doctor/configure/models/sessions
- [x] done CLI：positional/-p 自主编程入口
- [x] done CLI 实时流式事件渲染（本地协议集成通过）
- [ ] todo 原版完整 CLI 参数兼容层
- [ ] partial TUI 全屏交互界面（多行输入、异步流式、工具时间线、权限审批、多轮会话已实测；命令/会话/主题/终端面板待实现）
- [ ] partial Codex 风格 Blood 原生桌面 UI（原生窗口、侧边栏、会话区、输入框、模型选择、主题切换、异步流式、权限审批卡、运行活动胶囊、取消按钮、动画 diff/permission/settings 面板；仍需多轮视觉/交互打磨）
- [ ] partial 深色/浅色主题、动画、设置页、Diff 面板、终端面板（主题切换与 Diff 面板已有；动画/完整设置/终端待实现）

## 原版命令迁移（首批清单）

来源：`xai-grok-pager/src/app/cli.rs` 与用户指南。目标是逐项映射或明确替代。

- [ ] partial `agent`, `inspect`, `doctor`, `leader`, `configure`, `mcp`, `plugin`, `memory`, `models`, `sessions`, `usage`, `setup`, `share`, `wrap`, `export`, `trace`, `update`, `version`, `completions`, `worktree`, `disk-usage`, `workspace`, `dashboard`（已迁移 inspect/doctor/configure/models/sessions/usage/export/version 的核心形态；其余待实现；`mcp` 已有 list/add/remove）
- [ ] todo slash commands：`/new` `/resume` `/dashboard` `/compact` `/context` `/session-info` `/fork` `/rewind` `/edit-prompt` `/copy` `/export` `/quit` `/home` `/delete` `/rename` `/model` `/effort` `/always-approve` `/auto` `/multiline` `/history` `/compact-mode` `/vim-mode` `/minimal` `/fullscreen` `/plan` `/view-plan` `/memory` `/flush` `/dream` `/remember` `/hooks` `/plugins` `/marketplace` `/skills` `/imagine` `/imagine-video` `/loop` `/goal` `/deep-research` `/workflow` `/workflows` `/theme` `/feedback` `/btw` `/mcps` `/doctor` `/release-notes` `/docs` `/tutorial` `/import-claude`

## 测试、发行与证据

- [x] done Blood core 单元测试（30 个当前通过）
- [x] done Linux CLI 编译与 smoke test（version/doctor/configure/models/sessions）
- [ ] partial 真实模型 API 端到端测试（三种协议本地集成与桌面端到端已通过；真实商业 API key 尚未配置/验证）
- [ ] todo TUI/Desktop headless + GUI 测试
- [ ] todo 性能/稳定性/长会话测试
- [ ] todo Linux AppImage/DEB
- [ ] todo Windows MSI/EXE
- [ ] todo macOS DMG
- [ ] todo GitHub Actions 跨平台构建
- [ ] todo MP4 端到端视频、截图、日志、性能报告

## 已知技术风险

1. Blood v0.0.23 是 pre-alpha，官方明确在 1.0 前不保证兼容；`pkg/tls`/crypto 未经审计。最终发布说明必须如实披露，必要时用平台成熟 TLS 后端隔离。
2. Blood Windows x64 支持仍为 experimental；Windows/macOS 安装包必须用真实 Runner 验证，不能仅按交叉编译成功声称通过。
3. Linux 原生 UI 需要 Vulkan/wgpu-native v29 与 Wayland/XCB/xkbcommon/FreeType/HarfBuzz/Fontconfig 开发包。
