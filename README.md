# 白云浏览器

**[夸克网盘离线下载](https://pan.quark.cn/s/73014a13de2f)**　先将[管理器 rustsite.zip](https://pan.quark.cn/s/d9a378e2fe28) 和 `baiyun-browser-linux-x86_64.zip` 下载到电脑，无需解压。在宝塔「软件商店 → 第三方应用」导入管理器，再到「Rust 站点管理 → 快捷安装」上传应用包。 文件夹内附版本和 SHA-256 校验值。

[宝塔安装图解](#宝塔安装) · [下载 Linux x86_64 应用包](https://github.com/touensan/baiyun-rust-browser/releases/latest/download/baiyun-browser-linux-x86_64.zip) · [SHA-256](https://github.com/touensan/baiyun-rust-browser/releases/latest/download/baiyun-browser-linux-x86_64.zip.sha256) · [宝塔 Rust 站点管理器](https://github.com/touensan/baiyun-bt-rustsite/releases/latest)

在 Linux 服务器上运行一个由人和 Agent 共同操作的浏览器。用手机或电脑打开控制台，登录网站，切换标签页。Agent 可以通过 MCP 读取同一页面的文字和无障碍元素，点击、输入、截图。需要人工操作时，先让 Agent 暂停，完成后再让它继续。

Rust 程序内嵌控制台，通过匿名管道直接连接本机 Chromium，不监听调试端口。运行时无需 Node.js、Playwright、Python、X11 或数据库。首次打开页面时才启动内核，默认闲置 15 分钟后释放。休眠关闭标签页，未提交表单会丢失。常规资料保存在 DATA_DIR/profile，网站自行决定登录有效期。

<img src="docs/images/home.png" alt="手机首页" width="196"> <img src="docs/images/help.png" alt="桌面快捷键帮助" width="560">

## 准备一台服务器

已有服务器和宝塔面板？直接看[宝塔安装](#宝塔安装)。已有 Rust 站点管理器 3.1.0 或更高兼容版本？跳到[导入白云浏览器](#导入白云浏览器)。

**如果还没买服务器，我们极力推荐[雨云](https://www.rainyun.com/awa_?s=rustbt)。** 购买云服务器（RCS）时选 Linux x86_64，支持预装宝塔时可以直接勾选。等服务器运行后，从控制台点「管理面板」就能进入宝塔。[雨云开机与面板图解](https://www.rainyun.com/docs/products/rcs/buy/start)

[![雨云新人优惠，邀请码 awa](docs/images/rainyun-offer.png)](https://www.rainyun.com/awa_?s=rustbt)

[前往雨云注册](https://www.rainyun.com/awa_?s=rustbt)（推广链接），邀请码 **`awa`**。注册未满 3 个月并绑定微信的用户可按[活动规则](https://www.rainyun.com/docs/platform/reward/agent)领取首月五折券，适用产品和实际折扣以结算页为准。

第一次部署可从 **2 核、4 GB 内存、60 GB SSD** 起步，多标签页或多个实例需要更多内存。建议选择[普通独立公网 IPv4](https://www.rainyun.com/docs/products/rcs/manual/ip)。没有预装宝塔时，先按[宝塔官方教程](https://docs.bt.cn/getting-started/quick-installation-of-bt-panel)安装面板。

## 宝塔安装

**管理器只需装一次。** 两个 ZIP 都保留原样，无需解压。请下载下表中的成品包，GitHub 自动生成的 Source code 源码包不能直接安装。

| 下载最新版 | 上传位置 |
| --- | --- |
| [rustsite.zip](https://github.com/touensan/baiyun-bt-rustsite/releases/latest/download/rustsite.zip) · [校验文件](https://github.com/touensan/baiyun-bt-rustsite/releases/latest/download/rustsite.zip.sha256) | 宝塔软件商店 → 第三方应用 → 导入插件 |
| [baiyun-browser-linux-x86_64.zip](https://github.com/touensan/baiyun-rust-browser/releases/latest/download/baiyun-browser-linux-x86_64.zip) · [校验文件](https://github.com/touensan/baiyun-rust-browser/releases/latest/download/baiyun-browser-linux-x86_64.zip.sha256) | Rust 站点管理 → 快捷安装 → 选择 ZIP 文件 |

### 安装 Rust 站点管理器

使用宝塔 Linux 面板 13.x 主账号登录。服务器需要 Linux x86_64、systemd、浏览器运行库和字体，并允许非 root 用户启用 Chrome 沙箱。需要自动安装内核时，提前准备 curl、unzip、sha256sum、df 和 CA 证书。无需安装 Rust 或数据库。

打开 **软件商店 → 第三方应用 → 导入插件**，上传 `rustsite.zip`。核对名称「Rust 站点管理」后确认安装。下图用旧版演示入口，白云浏览器需要 **3.1.0 或更高兼容版本**。

![宝塔软件商店中的第三方应用和导入插件入口](docs/images/guide-import.png)

安装后进入 **软件商店 → 已安装**，找到「Rust 站点管理」，点右侧「设置」。打开项目列表后，点击左上方的 **快捷安装**。

![项目列表左上方第二个按钮为快捷安装](docs/images/plugin-start.png)

### 导入白云浏览器

点 **选择 ZIP 文件**，选择 `baiyun-browser-linux-x86_64.zip`，也可以直接拖入。文件已经在服务器上时，用下方「从服务器导入」选择路径，点击「识别文件」。

![快捷安装中的本机上传和服务器路径选择入口](docs/images/browser-pick.png)

### 配置访问方式与沙箱

1. **手机或电脑通过域名访问**时，先安装 Nginx，将空闲子域名解析到服务器，放行 80 和 443 端口。选择「网站（绑定域名）」，将图中的示例域名换成自己的域名。只在服务器上使用时，选择「仅本机访问」并保留默认项目名。
2. **控制台密码**供你登录，**独立 Agent 令牌**供 MCP 客户端使用。两者必须不同，各至少 12 个字符。令牌建议用 32 字节随机值转成十六进制，妥善保存。
3. 展开「查看 ZIP 的 SHA-256」，与上表的浏览器校验文件核对。确认应用 ID 为 `baiyun-browser` 且来源可信后，勾选 **浏览器沙箱** 和安装授权。沙箱需要创建用户、进程和网络命名空间。如果系统限制该权限，请检查系统策略，保留 Chrome 沙箱。
4. 网站模式点 **安装并开启 HTTPS**，仅本机访问点 **安装并启动**。

![网站模式下的域名、控制台密码、Agent 令牌、浏览器沙箱和安装按钮](docs/images/browser-config.png)

### 登录并验证

用自己的 HTTPS 域名打开控制台，输入控制台密码。首次启动如提示正在安装内核，请等安装完成，再在地址栏输入 `https://example.com`。看到 **Example Domain** 就说明浏览器能加载网页。仅访问 `/health` 只能确认控制服务正在运行。

仅本机访问时，可用 SSH 转发管理器分配的端口，本地与远端端口保持一致，再打开 `http://127.0.0.1:端口`。无法登录时核对 `BROWSER_ORIGIN` 与实际入口的协议、域名及端口，值不要带结尾斜杠。

## 首次启动与内核

应用包只包含控制程序、网页界面和安装清单。启动后优先使用 BROWSER_EXECUTABLE 指定的绝对路径，其次检查系统 Chrome 和 Chromium，最后复用应用数据目录中的已安装版本。没有内核时，服务在后台从 [Google 官方源](https://storage.googleapis.com/chrome-for-testing-public/159.0.8154.112/linux64/chrome-headless-shell-linux64.zip) 获取 [Chrome Headless Shell](https://developer.chrome.com/docs/automation-and-testing/headless-chrome-shell) 159.0.8154.112，下载约 126 MiB。下载和安装期间保留至少 20 GiB 且超过 10% 可用空间和 10% 可用 inode。安装过程不使用 root，不修改系统软件。

下载文件须为 131970436 字节，SHA-256 为 `698e182d4e1144476a76e1453057a7cd8b4a5532270ff8813942df620b02a802`。校验后在 DATA_DIR 的临时目录解压，检查版本后再整体移入正式目录。失败时在首页查看原因并重试。没有官方源访问条件时，可自行安装兼容的系统内核后重启。系统运行库、字体及沙箱权限仍由管理员负责。

内核固定版本随应用维护，不会自行滚动升级。推荐及时跟进新版本，或使用由操作系统持续维护的 Chromium。外部内核及其依赖遵循各自的许可。通过 MCP 调用 browser_state，engine.state 为 ready 时即可打开网页。

## 教程录制与文件传输（1.2.0）

普通浏览和无损截图无需 FFmpeg。录制时才启动服务器的 `/usr/bin/ffmpeg`，要求支持 libx264。使用系统软件源安装即可。录屏不需要桌面、麦克风或显卡。

1. 打开普通网页，进入 **菜单 → 教程录制**。默认 1440 × 1080，适合 4:3 横屏。可选 30 或 60 fps。宽高均为偶数，最大 2560 × 2048。想先检查布局，可点「仅应用尺寸」。同一菜单可直接保存当前视口的 PNG。
2. 需要遮挡时填写矩形，例如 `0,0,320,80;900,40,120,40`。以网页左上角为原点，依次为 x、y、宽、高，最多 8 处。矩形固定在画面上，只覆盖视频。页面滚动或跳转后请复查位置。
3. 点「开始录制」，通过右上角红色按钮暂停、继续或结束。录制期间保持同一标签和视口，可以跳转网页。开始前可分别设置鼠标轨迹、点击光圈、元素高亮和逐字输入，控制台会记住本设备的选择。逐字输入仅用于不超过 80 字节的短文本。录制时尝试隐藏顶层网页的密码、邮箱、电话及部分令牌输入框。**无法保证遮住页面正文、IP、跨域框架或自定义控件中的敏感信息**。使用独立测试环境，操作隐私数据前暂停，离开敏感页面后再继续。
4. 结束后进入 **菜单 → 文件**，保存同名的静音 MP4 和 JSONL 时间轴。时间轴使用去除暂停时长的毫秒时间，记录操作类型及相关坐标或元素编号，省略输入值、网址和文件名。配音、字幕与剪辑在外部处理。

录制使用 Chromium 网页画面，H.264 目标码率 15 Mbps，实际码率随内容变化。静态页面、网络等待和采集不足时按时间补帧，60 fps 输出不保证每秒有 60 个不同画面。单段最多 30 分钟，录制中会检查磁盘余量。关闭控制台不会停止录制，请主动结束。长视频建议使用支持保存文件对话框的桌面浏览器，其他浏览器单次导出上限为 128 MiB。

### 给网页上传文件

在「文件」里选择或拖入本地文件，上传完成后点「发到网页」，核对目标站点并输入文件框序号，第一个是 0。单文件最多 4 GiB，同名文件先移除再上传。网页下载默认关闭。开启后，普通标签的下载保存在服务器，点「刷新文件列表」查看进度，用完及时关闭。

**把下载的安装包直接用于网页上传**。确认下载完成并核实来源后，点「转为上传」。这会在服务器上传区保留独立副本，原下载仍在，不会自动发送给网站。请预留一份副本的空间。再打开目标网页，点「发到网页」。如果是插件弹窗，先打开弹窗再选择文件。文件框从 0 开始，先排主文档，再逐层排同源 iframe。跨域 iframe 不在支持范围内。

上传、下载和录制分别使用 DATA_DIR 下的 `uploads`、`downloads`、`recordings`。同一实例的控制端和 Agent 共享这些文件，隐身页不会清除它们。请及时移除不再需要的文件。

## 操作和权限

- 底部菜单可左右滑动。Alt+L 编辑地址，Alt+T 新建标签，Alt+数字切换标签，Alt+/ 查快捷键。设备或浏览器可能占用部分快捷键。
- 书签与查看历史存储在当前控制端的浏览器中。隐身页不写入该历史，关闭最后一个隐身页后销毁临时上下文。隐身不能隔离共用本实例的 Agent 或其他已授权控制端。
- 每个实例适合一个受信任的使用者。持有密码或令牌就能操作所有标签和已登录账号，可能触达服务器可访问的内部网络。不同信任域请分别部署，限制出站网络和访问来源。禁止把令牌放进网址、客户端源码和日志。网页内容不可信。对外发送、支付等操作需要单独的人为授权。
- 退出控制台会注销当前控制会话，不会注销网站。轮换令牌后重启服务。备份时先休眠，妥善保护资料目录。升级前保留上一版程序和对应资料备份。

## 接入 Agent

在客户端添加 Streamable HTTP MCP 服务，URL 为 https://你的域名/mcp。通过客户端密钥管理设置 Authorization 请求头，值为 Bearer、一个空格和 BROWSER_TOKEN。服务使用无状态 JSON 响应，支持 initialize、tools/list 和 tools/call。管理单个共享浏览器，控制台与 Agent 操作按请求串行执行。

可让 Agent 依次调用 browser_navigate、browser_snapshot、browser_activate、browser_text。点击用最近一次快照的 ref。browser_frame 返回 JPEG，browser_state 列出标签，browser_sleep 会关闭全部页面。页面变化后请重新读取快照。没有任意脚本执行工具。文件工具只接受隔离目录中的单个文件名。

### Agent 录制示例

依次调用下列 MCP 工具。普通网页打开后再开始录制。

| 工具 | 示例参数 |
| --- | --- |
| `browser_viewport` | `{"width":1440,"height":1080}` |
| `browser_record` | `{"fps":60,"mask":""}` |
| `browser_move` 或 `browser_click` | `{"x":200,"y":160}` |
| `browser_pause`、`browser_resume`、`browser_stop` | `{}` |
| `browser_files`、`browser_png` | `{}` |

`browser_record` 可传四个可选布尔参数 `pointer`、`ripple`、`highlight`、`typing`，默认全部开启。核实下载内容并获得确认后，调用 `browser_reuse`，例如 `{"name":"rustsite.zip","confirmed":true}`，然后用 `browser_attach` 发送到指定文件框。

用 `browser_state` 查看 recording。用 `browser_upload` 逐片提交 kind 为 uploads、name、offset、Base64 字符串 data 和布尔值 final，每片原始数据最多 128 KiB。上传后用 `browser_attach` 指定 name 和从 0 开始的 index，或用 `browser_drop` 指定 name、x、y。用 `browser_downloads` 设置 enabled。用 `browser_readFile` 传 kind、name、offset 读取分片，按解码后长度更新偏移。用 `browser_removeFile` 传 kind、name 删除文件。

## 独立运行与开发

从源码构建使用 cargo build --locked --release。运行时以非特权用户提供独立、权限为 0700 的 DATA_DIR 及上述两个秘密环境变量。默认只监听 127.0.0.1:8787。PORT 可指定其他端口，BROWSER_IDLE_SECONDS 可设为 10 至 86400 秒。使用独立域名反代时设置 BROWSER_ORIGIN，所有路径转发到同一服务。

[本项目使用 MIT 许可证](LICENSE)。

tests/smoke.py 是隔离测试，需独立动态用户、私有临时目录、仅回环网络、已安装的内核和 Python 3。参数为编译出的可执行文件路径。不要在现有用户资料目录运行测试。tests/studio.py 在同样环境下额外验证文件与录制功能，需要 FFmpeg 和 ffprobe。

## 设计参考

从 [surf](https://surf.suckless.org/) 和 [Cog](https://github.com/Igalia/cog) 借鉴界面与内核分离，从 [qutebrowser](https://qutebrowser.org/) 借鉴键盘优先的操作。手机端参考 Via 的首页与底部菜单，图标及代码为独立实现。

问题反馈：[wsygxb@qq.com](mailto:wsygxb@qq.com)

<details>
<summary>微信</summary>

<img src="docs/contact/wechat-feedback.jpg" width="240" alt="微信二维码">

</details>
