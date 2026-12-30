# 白云浏览器

[下载 Linux x86_64 应用包](https://github.com/touensan/baiyun-rust-browser/releases/latest/download/baiyun-browser-linux-x86_64.zip) · [SHA-256](https://github.com/touensan/baiyun-rust-browser/releases/latest/download/baiyun-browser-linux-x86_64.zip.sha256) · [宝塔 Rust 站点管理器](https://github.com/touensan/baiyun-bt-rustsite/releases/latest)

在 Linux 服务器上运行一个由人和 Agent 共同操作的浏览器。用手机或电脑打开控制台，登录网站，切换标签页。Agent 可以通过 MCP 读取同一页面的文字和无障碍元素，点击、输入、截图。需要人工操作时，先让 Agent 暂停，完成后再让它继续。

Rust 程序内嵌控制台，通过匿名管道直接连接本机 Chromium，不监听调试端口。运行时无需 Node.js、Playwright、Python、X11 或数据库。首次打开页面时才启动内核，默认闲置 15 分钟后释放。休眠关闭标签页，未提交表单会丢失。常规资料保存在 DATA_DIR/profile，网站自行决定登录有效期。

<img src="docs/images/home.png" alt="手机首页" width="196"> <img src="docs/images/help.png" alt="桌面快捷键帮助" width="560">

## 宝塔安装

1. 准备 Linux x86_64、systemd、[Rust 站点管理器 3.1.0 或后续兼容版本](https://github.com/touensan/baiyun-bt-rustsite)。服务器应允许非 root 用户启用 Chrome 沙箱，安装浏览器运行库和所需字体。没有系统内核时请准备 curl、unzip、sha256sum、df 和 CA 证书。
2. 核对应用包 SHA-256。进入「快捷安装」，选择 baiyun-browser-linux-x86_64.zip。推荐使用独立域名，选择网站并配置 HTTPS。仅本机访问可选择内部项目。
3. 填写不同的控制台密码和 Agent 令牌。各至少 12 个字符，令牌推荐 32 字节随机值转成十六进制。仅对核实过的包勾选浏览器沙箱权限。它允许该服务创建 user、pid 和 net 命名空间。若系统禁止非特权用户命名空间，先检查系统策略。请勿关闭 Chrome 沙箱。
4. 登录并打开测试网址。/health 检查控制服务是否存活，打开网址才能验证内核。无法登录时核对 BROWSER_ORIGIN 与实际入口的协议、域名及端口，值不要带结尾斜杠。内部项目经 SSH 转发时本地端口和远端端口应相同，使用 http://127.0.0.1 加该端口访问。

## 首次启动与内核

应用包只包含控制程序、网页界面和安装清单。启动后优先使用 BROWSER_EXECUTABLE 指定的绝对路径，其次检查系统 Chrome 和 Chromium，最后复用应用数据目录中的已安装版本。没有内核时，服务在后台从 [Google 官方源](https://storage.googleapis.com/chrome-for-testing-public/159.0.8154.112/linux64/chrome-headless-shell-linux64.zip) 获取 [Chrome Headless Shell](https://developer.chrome.com/docs/automation-and-testing/headless-chrome-shell) 159.0.8154.112，下载约 126 MiB。下载和安装期间保留至少 20 GiB 且超过 10% 可用空间和 10% 可用 inode。安装过程不使用 root，不修改系统软件。

下载文件须为 131970436 字节，SHA-256 为 `698e182d4e1144476a76e1453057a7cd8b4a5532270ff8813942df620b02a802`。校验后在 DATA_DIR 的临时目录解压，检查版本后再整体移入正式目录。失败时在首页查看原因并重试。没有官方源访问条件时，可自行安装兼容的系统内核后重启。系统运行库、字体及沙箱权限仍由管理员负责。

内核固定版本随应用维护，不会自行滚动升级。推荐及时跟进新版本，或使用由操作系统持续维护的 Chromium。外部内核及其依赖遵循各自的许可。通过 MCP 调用 browser_state，engine.state 为 ready 时即可打开网页。

## 操作和权限

- 底部菜单可左右滑动。Alt+L 编辑地址，Alt+T 新建标签，Alt+数字切换标签，Alt+/ 查快捷键。设备或浏览器可能占用部分快捷键。
- 书签与查看历史存储在当前控制端的浏览器中。隐身页不写入该历史，关闭最后一个隐身页后销毁临时上下文。隐身不能隔离共用本实例的 Agent 或其他已授权控制端。
- 每个实例适合一个受信任的使用者。持有密码或令牌就能操作所有标签和已登录账号，可能触达服务器可访问的内部网络。不同信任域请分别部署，限制出站网络和访问来源。禁止把令牌放进网址、客户端源码和日志。网页内容不可信。对外发送、支付等操作需要单独的人为授权。
- 退出控制台会注销当前控制会话，不会注销网站。轮换令牌后重启服务。备份时先休眠，妥善保护资料目录。升级前保留上一版程序和对应资料备份。

## 接入 Agent

在客户端添加 Streamable HTTP MCP 服务，URL 为 https://你的域名/mcp。通过客户端密钥管理设置 Authorization 请求头，值为 Bearer、一个空格和 BROWSER_TOKEN。服务使用无状态 JSON 响应，支持 initialize、tools/list 和 tools/call。管理单个共享浏览器，控制台与 Agent 操作按请求串行执行。

可让 Agent 依次调用 browser_navigate、browser_snapshot、browser_activate、browser_text。点击用最近一次快照的 ref。browser_frame 返回 JPEG，browser_state 列出标签，browser_sleep 会关闭全部页面。页面变化后请重新读取快照。没有任意脚本执行工具，也不开放宿主机文件上传或下载。

## 独立运行与开发

从源码构建使用 cargo build --locked --release。运行时以非特权用户提供独立、权限为 0700 的 DATA_DIR 及上述两个秘密环境变量。默认只监听 127.0.0.1:8787。PORT 可指定其他端口，BROWSER_IDLE_SECONDS 可设为 10 至 86400 秒。使用独立域名反代时设置 BROWSER_ORIGIN，所有路径转发到同一服务。

[本项目使用 MIT 许可证](LICENSE)。

tests/smoke.py 是隔离测试，需独立动态用户、私有临时目录、仅回环网络、已安装的内核和 Python 3。参数为编译出的可执行文件路径。不要在现有用户资料目录运行测试。

## 设计参考

从 [surf](https://surf.suckless.org/) 和 [Cog](https://github.com/Igalia/cog) 借鉴界面与内核分离，从 [qutebrowser](https://qutebrowser.org/) 借鉴键盘优先的操作。手机端参考 Via 的首页与底部菜单，图标及代码为独立实现。

问题反馈：[wsygxb@qq.com](mailto:wsygxb@qq.com)

<details>
<summary>微信</summary>

<img src="docs/contact/wechat-feedback.jpg" width="240" alt="微信二维码">

</details>
