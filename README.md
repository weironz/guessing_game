# 猜数字游戏

一个使用 Rust 开发的 Windows 桌面猜数字小游戏。

项目使用 `eframe/egui` 构建图形界面，支持中文显示，包含现代化的浅色卡片式布局，并提供 Windows 安装脚本与应用图标资源。

## 功能

- 图形化窗口界面
- 随机生成 `1-100` 之间的数字
- 输入猜测后提示太大、太小或猜对
- 支持一键重新开始
- Windows 下自动加载中文字体，避免乱码
- 提供 Inno Setup 安装脚本

## 运行环境

- Rust `1.94+`
- Windows

## 本地运行

在项目根目录执行：

```bash
cargo run
```

## 构建发布版

```bash
cargo build --release
```

生成后的可执行文件位于：

```text
target/release/guessing_game.exe
```

## 生成安装程序

本项目使用 Inno Setup 生成 Windows 安装包。

1. 先安装 Inno Setup 6
2. 在项目根目录执行：

```powershell
& "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" ".\installer.iss"
```

生成后的安装程序位于：

```text
target/installer/猜数字游戏-安装程序.exe
```

## 项目结构

```text
guessing_game/
├─ assets/          图标资源
├─ src/
│  └─ main.rs       主程序与界面逻辑
├─ build.rs         Windows 图标资源编译脚本
├─ installer.iss    Inno Setup 安装脚本
├─ Cargo.toml       Rust 项目配置
└─ README.md
```

## 技术说明

- GUI 框架：`eframe` / `egui`
- 随机数：`rand`
- Windows 图标资源：`winres`

## 上传到 Git 仓库

如果你已经有远程仓库地址，可以在项目根目录执行：

```bash
git remote add origin <你的仓库地址>
git add .
git commit -m "Initial commit"
git push -u origin master
```

如果远程仓库默认分支想用 `main`，也可以改成：

```bash
git branch -M main
git remote add origin <你的仓库地址>
git add .
git commit -m "Initial commit"
git push -u origin main
```

## 说明

当前仓库中的 `target/` 已通过 `.gitignore` 忽略，不会被提交到 Git 仓库。
