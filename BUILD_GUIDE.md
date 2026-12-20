# 构建与迁移说明(场景隐藏/收藏筛选功能)

> 本文件由 AI 协助工作生成,记录本次功能开发的完整状态、自动构建方式和后续迁移指引。
> 完成发布后可按需删除或保留。

## 一、本次改动内容

**功能**:首页(包列表)新增两个高级筛选,按"包内场景的隐藏/收藏状态"过滤包:

| 筛选项 | 选项 | 语义 |
|---|---|---|
| 隐藏 | 全部 / **未隐藏** / 含隐藏 | 未隐藏 = **排除**含隐藏场景的包;无标记的包保留(排除式语义) |
| 收藏 | 全部 / **含收藏** | 仅显示含收藏场景的包 |

### 提交清单(基于上游 v2.0.4 分支之上)

| 提交 | 说明 |
|---|---|
| `a9731bd` | fix: 平台隔离 windows 依赖与 winfs 模块(新增 `winfs_stub.rs`),使非 Windows 主机可编译测试 |
| `b6f604e` | feat: 首页场景隐藏/收藏筛选(后端 `/vars` 的 `scene_hide`/`scene_fav` 参数 + 前端两个下拉框 + 中英文案 + 单元测试) |
| `65a8df9` | chore: 版本号升级到 2.0.5(VERSION / Cargo.toml / Cargo.lock / pubspec.yaml 四处同步) |
| `cc24693` | merge: 合并 fork master(FUNDING.yml) |

### 关键实现位置(供后续 AI/开发者参考)

- 后端过滤逻辑纯函数:`varManager_backend/src/api/mod.rs` → `scene_flag_filter_parts()`
- SQL 聚合 JOIN:同文件 `list_vars()` 内(同时用于 count 与 list 两条 SQL)
- 前端查询参数:`varmanager_flutter/lib/core/backend/query_params.dart` → `VarsQueryParams.sceneHide / sceneFav`
- 前端 UI:`varmanager_flutter/lib/features/home/home_page.dart`(高级筛选区,disabled 下拉框之后)
- 文案:`varmanager_flutter/lib/l10n/app_en.arb` / `app_zh.arb`(`sceneFilterAllLabel` 等 4 个键)

### 本地验证结果

- 后端:`cargo test` → 52 通过(含 4 个新测试),0 警告
  - 剩余 6 个失败为**上游原有**的 Windows 路径断言(硬编码 `C:\` 分隔符),仅在 Linux 上失败,Windows CI 不受影响
- 前端:`flutter analyze` → No issues found(Flutter 3.38.5 / Dart 3.14.4)

## 二、自动构建(GitHub Actions)

仓库自带完整 CI:`.github/workflows/build.yml`,运行在 `windows-latest`。

### 触发方式

1. **推送 master 且 VERSION 文件有变化**(全自动发版):
   - 自动执行 `build.ps1 -Action release`(Flutter release + Cargo release)
   - 自动打 tag `V<版本号>`(本次为 `V2.0.5`)
   - 自动创建 GitHub Release 并上传 `varManager_2.0.5.zip`(**这就是 Windows x64 便携包,解压即用**)
2. **手动触发(workflow_dispatch)**:Actions 页面 → varManager CI → Run workflow
   - 只构建并上传 Artifact(不建 tag/Release),从该次运行页面下载 artifact

### 本地构建(可选,需 Windows)

前置:Windows 10/11 + Visual Studio C++ 工具链 + Flutter stable + Rust(仓库已用 `rust-toolchain.toml` 锁定 1.92)

```powershell
.\build.ps1 -Action release   # 产物在 release\varManager_<版本>\
.\build.ps1 -Action clean     # 清理
```

> 注意:CI 构建使用 `cargo build --locked`,改 `Cargo.toml` 版本号时必须同步 `Cargo.lock`(用 `cargo check` 自动刷新后一并提交)。
> 版本号只需改根目录 `VERSION`,构建脚本会自动同步 pubspec.yaml 和 Cargo.toml,但**提交前手动同步更稳**。

## 三、AI 工作迁移指引

### 当前状态

- 代码已全部完成并验证,**已推送到本 fork**
- 待办:等 CI 构建完成 → 从 Release 页下载 `varManager_2.0.5.zip` 验证首页筛选功能

### 新环境快速上手

```bash
# 1. 本仓库(/opt/git/varManager)即工作目录,远程 origin 指向 fork
git remote -v   # origin = git@github.com:supersongssr/varManager.git
git checkout feature/home-scene-hide-fav-filter

# 2. 依赖工具(本机已装):Rust 1.92(rustup)、pkg-config、libssl-dev
#    Flutter 3.38.5 在 /opt/flutter(bin 未入 PATH,用前 export)
#    独立 Dart SDK 在 /tmp/dart-sdk(临时)

# 3. 后端测试
source ~/.cargo/env && cd varManager_backend && cargo test

# 4. 前端检查
export PATH=/opt/flutter/bin:$PATH && cd varmanager_flutter && flutter pub get && flutter analyze
```

### 与上游保持同步

```bash
git remote add upstream git@github.com:bustesoul/varManager.git   # 只读(无推送权)
git fetch upstream master
git merge upstream/master    # 需要时同步上游改动
```

### CI 状态查询(无需登录,公开仓库匿名 API)

```bash
curl -s "https://api.github.com/repos/supersongssr/varManager/actions/runs?per_page=3" | \
  grep -E '"status"|"conclusion"|"head_branch"'
```

## 四、注意事项

- 上游 `bustesoul/varManager` 无推送权限(本机 SSH 身份为 supersongssr),改动一律走 fork + PR
- Linux 上 `winfs` 使用 stub 实现(符号链接相关函数返回错误),仅影响本地测试,Windows 构建走真实实现 `winfs.rs`
- l10n:CI 构建时会从 `.arb` 重新生成 `lib/l10n/app_localizations*.dart`,改文案请改 `.arb` 源文件
