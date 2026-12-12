# Aevum 0.23.3

新增标签页分组、贝茨编号、扫描清理和关于窗口版本信息复制，改进 XFA 时间字段处理与页面导航。

本版合入 [上游 pdfcraft](https://github.com/storytold/pdfcraft/commit/4ba163843b92d8d4f1c0dfa72b231317faa18e98)，保留色带图标和三色共用标志，更新简体和繁体中文。界面可自动跟随系统语言，也可在设置中指定。本项目为独立维护的 Apple Silicon 版本，原作者与贡献者的署名和许可随包提供。

修复新版 macOS 预装苹方字体的查找路径。中英文界面优先使用 Mac 自带的 SF 和苹方（简体 SC、繁体 TC），苹方不可用时优先使用对应地区的系统黑体，再回退到随包的 Noto Sans CJK。文档字体和导出排版保持原样。

## 手动升级

1. 下载 `aevum-0.23.3-macos-aarch64.dmg` 和 `SHA256SUMS.txt`，在下载目录运行 `shasum -a 256 aevum-0.23.3-macos-aarch64.dmg`，核对同名文件的摘要。
2. 保存文档并退出 Aevum。打开 DMG，将 Aevum.app 拖入“应用程序”，确认替换旧版，再推出磁盘映像。
3. 从“应用程序”启动，打开“关于”核对 0.23.3。本版本采用 ad-hoc 签名，未经 Apple 公证。若系统拦截，请先确认下载来源和摘要，再按 macOS“系统设置 → 隐私与安全性”中的提示选择“仍要打开”。

旧版安装器会核验上游 Apple Team ID，无法用它自动替换此独立签名包。更新检查和源代码均指向 [本分支](https://github.com/frangled123/pdfcraft/tree/macos-arm64)。保留原有文档格式和 `pdfcraft-cli` 命令。
