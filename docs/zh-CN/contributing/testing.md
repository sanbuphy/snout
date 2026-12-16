# 测试与检查

一个改动和一个 pull request 之间隔着四条命令，CI 每次都会跑：

| 命令 | 检查什么 |
|---|---|
| `cargo fmt --all --check` | 格式 |
| `cargo clippy --all-targets -- -D warnings` | lint |
| `cargo test --release` | 单元测试 |
| `python3 scripts/selftest.py` | 真实界面，从头到尾走一遍 |

## 单元测试

`cargo test --release` 跑 59 个测试。它们和被测的代码在同一个文件里，就在旁边，
放在 `#[cfg(test)]` 下：树图、扫描器的目录树和批次、布局、文件类型、演示盘、主题。
大多根本不需要磁盘——目录树是在内存里建的——除了六个（`getattrlistbulk`
解析器的，只在 macOS 上有）之外，在哪个系统上都能跑。有一个会读系统字体，
读不到的地方它会自己跳过。

代码里的一条新规矩，旁边就该有一个测试：没有这条规矩时它会失败。

## 自测

`scripts/selftest.py` 在临时目录里建一块小的演示盘，让应用以深色和浅色模式各跑两遍：

- **不开窗口**，用真实的点击、右键、双击和按键经由界面库自己的输入管线来操作——
  不需要窗口，也不需要屏幕录制权限。CI 每次改动跑的就是这一遍，发布之前过的也是它。
- **开着窗口**，把每一步的截图存到 `target/selftest/`。

两遍都会走完扫描、缩放、搜索、右键菜单、两个确认框、一次真实的「移到废纸篓」、
内容列表、一次重新扫描、一次移除位置和 `…` 菜单里的主题。开窗口的那一趟最后会像点红色按钮那样关掉窗口，
五秒后程序若还在运行就判失败：「关掉窗口就什么都不剩」靠的就是这个。

有一件事要知道：每一趟都会把**那棵临时目录树里的一个文件**移进你的废纸篓——
它测的就是这个功能——然后立刻按文件的身份把它放回去。它只在所扫描的目录位于
系统临时目录之下时才这么做。

只跑不开窗口的那一遍：

```sh
./target/release/snout --selftest --headless DemoDisk
```

### 加一条检查

自测是 `src/app/selftest.rs` 里一串编了号的步骤（`drive()`）。每一步把界面带到
某个状态，然后调用：

```rust
self.check("应该成立的事", ok, "实际看到的情况");
```

它打印一行 `[selftest] CHECK …`，`ok` 为假时整次运行失败。要证明一个 bug
修好了：加上本来能抓到它的那一步，看它在修复前失败、修复后通过。

## 字节总数

```sh
./scripts/accuracy.sh ./target/release/snout DemoDisk ~/Downloads
```

每次扫描前后各量一次 `du -l`，两种扫描器都量，对每棵树给出一个结论。动了扫描器
（`src/scan.rs`、`src/bulk/`）之后就跑它。pull request 上的 CI 不跑它；
发布工作流在每次构建、发布任何东西之前跑。它是为了什么，见
[大小是怎么算的](../reference/sizes)。

## 帧的预算

```sh
./target/release/snout --bench --headless DemoDisk
```

怎么读它的输出、什么时候跑它，见[让 snout 更快](./performance)。

## 一棵用来测试的树

```sh
python3 scripts/demo_tree.py DemoDisk --scale 0.1
```

一棵用 APFS 克隆搭出来的真实文件树，几乎不占磁盘空间；它需要一块 APFS 磁盘才能跑。
它不是内存里的那块演示盘：那块是给界面和出图用的，一个文件都没有。
[演示盘与文档里的图片](./pictures) 说了哪个是用来做什么的。
