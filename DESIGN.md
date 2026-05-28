# td · Design

## 1. 产品定位

**对标**：tcpdump（1988 起 C 工具）。
**痛点**：
- C 代码库，长 CVE 历史
- 输出难读、不结构化
- 没有 HTTPS 解密能力
- 不支持 pcapng DSB（解密元数据嵌入）
- 不支持 HTTP/2 / gRPC 一等公民解码
- 跨平台体验糟（Windows-Npcap 麻烦）

**`td` 的差异化**：
1. JSON-first 输出，每个 event 结构化
2. TLS 解密能力（复用 ngr 验证过的 obs-tls）
3. pcapng + DSB（让 Wireshark 直接打开就能看明文）
4. eBPF 后端（无 root 高性能）
5. **同样的 BPF 语法** —— 用户的肌肉记忆完整保留

## 2. CLI

```
td [OPTIONS] [BPF_FILTER]

  BPF_FILTER：完全兼容 tcpdump 语法
```

主要 flag（与 tcpdump 大致对齐）：

| flag | 对标 tcpdump | 作用 |
|---|---|---|
| `-i, --iface` | `-i` | 接口 |
| `-r, --read` | `-r` | 读 pcap 文件 |
| `-w, --write` | `-w` | 写 pcapng（注意是 pcapng，不是 pcap） |
| `-s, --snaplen` | `-s` | 抓包长度 |
| `-c, --count` | `-c` | N 个包后退出 |
| `-n` | `-n` | 不反查 DNS（td 默认就不反查） |
| `--tls` | — | TLS 解密 |
| `--keylog` | — | keylog 路径 |
| `-o, --output` | — | human/json/ndjson |
| `--tui` | — | TUI |
| `-q, --quiet` | `-q` | 简洁模式 |
| `-X` | `-X` | hex dump payload |

## 3. 数据流

与 ngr 几乎一样，复用 obs-*：

```
obs-capture ─► obs-decode ─► obs-render
                  │
                  └─ obs-tls (optional)
```

**关键差异**：td 不做正则匹配，只做"全量输出"。

## 4. 输出契约

### human

模仿 tcpdump 的行风格，但加色：

```
10:11:12.345678  IP 10.0.0.5.42312 > 10.0.0.10.443  TCP  Flags [P.] seq 1:1453 len 1452  [TLS handshake: ClientHello sni=example.com alpn=h2]
```

### json

每事件一对象，shape 与 ngr 相同（共享 obs-core 定义）。

### pcapng

写 `Section Header Block` → `Interface Description Block` → 每包 `Enhanced Packet Block` → 可选 `Decryption Secrets Block`（嵌入 TLS keylog）。

**DSB 让 Wireshark 能直接解密**——这是 td 的独门绝技。竞品 tcpdump / tshark 都得手动配 keylog。

## 5. TUI（Phase 2 中后期）

布局：
```
┌── Top: flow list (sortable: bytes, packets, last seen, sni) ──┐
├── Bottom: packet detail (hex dump + decoded headers) ─────────┤
│                                                                │
└── Status bar: capture stats / keybinding hint ─────────────────┘
```

## 6. 性能预算

- 1 Gbps line rate：dropped < 0.01%
- 10 Gbps with eBPF + AF_PACKET：dropped < 0.1%（要做 ring buffer 调优）
- TLS 解密在 100 MB/s HTTPS：dropped < 1%

## 7. 测试

- 复用 obs-decode 的 pcap fixture
- 加 td-specific：pcapng 写入回环 test（写出去再用 `tshark -r` 验证可读）
- 加 e2e：起 nginx + ApacheBench，跑 td 收 1000 包，统计 100% 无丢失

## 8. 与 tcpdump 100% 兼容性

不是目标。**只在 BPF 表达式语法层兼容**。
- `td -i eth0 'tcp port 443'` 能跑 ✅
- `tcpdump -nn -i eth0 -X 'port 80'` 直接换成 `td` 不一定行（td 的 flag 字母可能不同；但 BPF 表达式照搬）

文档要明确"BPF 兼容、CLI 不严格兼容"。

## 9. 风险点

- **pcapng + DSB 实现复杂**：DSB 是相对新的 block type，wireshark 8.0+ 才完美支持。低版本可能解析失败。需要兼容性测试。
- **AF_PACKET 性能调优**：block size / block count / mmap regio 调优是个细活，先用 pcapng_writer 的预设。
- **tcpdump 用户惯性大**：发布时容易被"你又一个 tcpdump 替代品"质疑。**用 DSB + JSON 故事，不是性能故事来差异化**。

## 10. 不在范围内

- ❌ 主动注入流量
- ❌ 解析 SSH 协议（除了 SSH 握手元数据）
- ❌ Layer-7 deep packet inspection 业务逻辑（那是 IDS / Suricata 的事）
