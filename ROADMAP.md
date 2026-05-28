# td · Roadmap

> Phase 2（M5-M7，3 个月）。前提：`ngr` 0.1.0 已发布且 `obs-*` 已升至 0.2.0 稳定。

## 双周 7（W19-W20）— obs-* 0.2 + td 骨架

| ID | 任务 | 工时 |
|---|---|---|
| TD1.1 | obs-* 锁定 0.2.0 API（与 ngr 集成测试同步） | 6h |
| TD1.2 | obs-capture::af_packet_backend MVP（TPACKET_v3） | 12h |
| TD1.3 | td 仓库 `cargo new --bin` + Cargo.toml + 最小 main 跑通 BPF filter + dump 五元组 | 4h |
| TD1.4 | td --output human：实现 tcpdump 风格的行输出 | 6h |

## 双周 8（W21-W22）— Human / JSON 完整输出

| ID | 任务 | 工时 |
|---|---|---|
| TD2.1 | td --output ndjson / json（直接用 obs-render） | 2h |
| TD2.2 | td -X (hex dump) | 3h |
| TD2.3 | td -c <N> count limit | 1h |
| TD2.4 | td -r <PATH> 读 pcap 文件 | 2h |
| TD2.5 | td 的协议 hint：扩展 obs-decode 的 L7 输出到 human renderer | 6h |
| TD2.6 | snapshot tests：5 个 fixture 的 human / json 输出 | 4h |

## 双周 9（W23-W24）— Pcapng + DSB

| ID | 任务 | 工时 |
|---|---|---|
| TD3.1 | obs-render::PcapngRenderer：SHB + IDB + EPB | 10h |
| TD3.2 | obs-render::PcapngRenderer：DSB（嵌入 TLS keylog） | 6h |
| TD3.3 | td -w <PATH> wiring | 2h |
| TD3.4 | e2e test：td -w out.pcapng --tls + `tshark -r out.pcapng` 能直接看解密的 HTTP/2 | 6h |
| TD3.5 | 文档 docs/pcapng-dsb.md：解释 DSB 是什么、怎么用 | 3h |

## 双周 10（W25-W26）— AF_PACKET 性能补强

| ID | 任务 | 工时 |
|---|---|---|
| TD4.1 | obs-capture::auto() 加上 detection（root + caps → AF_PACKET，否则 libpcap） | 4h |
| TD4.2 | benchmark：libpcap vs AF_PACKET vs tcpdump on 10G traffic | 8h |
| TD4.3 | 性能优化：基于 flamegraph 抠 hot path | 12h |
| TD4.4 | bench 文档 docs/benchmarks.md | 4h |

## 双周 11（W27-W28）— TUI

| ID | 任务 | 工时 |
|---|---|---|
| TD5.1 | td --tui：flow list + packet detail + status bar | 12h |
| TD5.2 | 钻取动作：选 flow 看明细、F 搜索、空格暂停 | 6h |
| TD5.3 | dogfood 一周自用 | — |

## 双周 12（W29-W30）— Release Prep

| ID | 任务 | 工时 |
|---|---|---|
| TD6.1 | README 完工（asciinema + benchmark） | 4h |
| TD6.2 | cargo-dist release workflow | 2h |
| TD6.3 | rc1 → alpha tester 反馈 → rc2 → 0.1.0 GA | — |
| TD6.4 | Show HN：标题 "Show HN: td – a modern tcpdump that speaks JSON and decodes TLS 1.3" | — |

## 退路

如果 W19-W22 OBS-* 0.2 拖延，把 `td` 推迟到 M7-M9 也无大碍。`ngr` 用户基数还在涨。

## DoD

- [ ] BPF 语法 100% 兼容 tcpdump（用 tcpdump 的测试套件做回归）
- [ ] `td -w out.pcapng --tls` 产物能在 Wireshark 直接解密
- [ ] benchmark vs tcpdump 公开
- [ ] CHANGELOG 完整
