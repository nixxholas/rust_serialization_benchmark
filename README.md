<!-- AUTOMATICALLY GENERATED, DO NOT EDIT -->
<!-- edit README.md.template instead -->

# Rust serialization benchmark

The goal of these benchmarks is to provide thorough and complete benchmarks for various rust
serialization frameworks.

## These benchmarks are a work in progress

These benchmarks are still being developed and pull requests to improve benchmarks are welcome.

## [Interactive site](https://djkoloski.github.io/rust_serialization_benchmark/)

Calculate the number of messages per second that can be sent/received with various rust serialization frameworks and compression libraries.
[Documentation](pages/README.md)

## Format

All tests benchmark the following properties (time or size):

* **Serialize**: serialize data into a buffer
* **Deserialize**: deserializes a buffer into a normal rust object
* **Borrow**: deserializes a buffer into a rust object that borrows string data from the input, with lifetime
* **Size**: the size of the buffer when serialized
* **Zlib**: the size of the buffer after zlib compression
* **Zstd**: the size of the buffer after zstd compression
* **Zstd Time**: the time taken to compress the serialized buffer with zstd

Zero-copy deserialization libraries have an additional set of benchmarks:

* **Access**: accesses a buffer as structured data
* **Read**: runs through a buffer and reads fields out of it
* **Update**: updates a buffer as structured data

Some benchmark results may be italicized and followed by an asterisk. Mouse over these for more details on what situation was benchmarked. Other footnotes are located at the bottom.

## Last updated: 2025-10-17 06:23:50

<details><summary>Runtime info</summary>

### `rustc` version

```
rustc 1.92.0-nightly (53a741fc4 2025-10-16)
binary: rustc
commit-hash: 53a741fc4b8cf2d8e7b1b2336ed8edf889db84f4
commit-date: 2025-10-16
host: x86_64-unknown-linux-gnu
release: 1.92.0-nightly
LLVM version: 21.1.3
```

### CPU info

```
Architecture:                         x86_64
CPU op-mode(s):                       32-bit, 64-bit
Address sizes:                        48 bits physical, 48 bits virtual
Byte Order:                           Little Endian
CPU(s):                               4
On-line CPU(s) list:                  0-3
Vendor ID:                            AuthenticAMD
Model name:                           AMD EPYC 7763 64-Core Processor
CPU family:                           25
Model:                                1
Thread(s) per core:                   2
Core(s) per socket:                   2
Socket(s):                            1
Stepping:                             1
BogoMIPS:                             4890.86
Flags:                                fpu vme de pse tsc msr pae mce cx8 apic sep mtrr pge mca cmov pat pse36 clflush mmx fxsr sse sse2 ht syscall nx mmxext fxsr_opt pdpe1gb rdtscp lm constant_tsc rep_good nopl tsc_reliable nonstop_tsc cpuid extd_apicid aperfmperf tsc_known_freq pni pclmulqdq ssse3 fma cx16 pcid sse4_1 sse4_2 movbe popcnt aes xsave avx f16c rdrand hypervisor lahf_lm cmp_legacy svm cr8_legacy abm sse4a misalignsse 3dnowprefetch osvw topoext vmmcall fsgsbase bmi1 avx2 smep bmi2 erms invpcid rdseed adx smap clflushopt clwb sha_ni xsaveopt xsavec xgetbv1 xsaves user_shstk clzero xsaveerptr rdpru arat npt nrip_save tsc_scale vmcb_clean flushbyasid decodeassists pausefilter pfthreshold v_vmsave_vmload umip vaes vpclmulqdq rdpid fsrm
Virtualization:                       AMD-V
Hypervisor vendor:                    Microsoft
Virtualization type:                  full
L1d cache:                            64 KiB (2 instances)
L1i cache:                            64 KiB (2 instances)
L2 cache:                             1 MiB (2 instances)
L3 cache:                             32 MiB (1 instance)
NUMA node(s):                         1
NUMA node0 CPU(s):                    0-3
Vulnerability Gather data sampling:   Not affected
Vulnerability Itlb multihit:          Not affected
Vulnerability L1tf:                   Not affected
Vulnerability Mds:                    Not affected
Vulnerability Meltdown:               Not affected
Vulnerability Mmio stale data:        Not affected
Vulnerability Reg file data sampling: Not affected
Vulnerability Retbleed:               Not affected
Vulnerability Spec rstack overflow:   Vulnerable: Safe RET, no microcode
Vulnerability Spec store bypass:      Vulnerable
Vulnerability Spectre v1:             Mitigation; usercopy/swapgs barriers and __user pointer sanitization
Vulnerability Spectre v2:             Mitigation; Retpolines; STIBP disabled; RSB filling; PBRSB-eIBRS Not affected; BHI Not affected
Vulnerability Srbds:                  Not affected
Vulnerability Tsx async abort:        Not affected
```

</details>

## `log`

This data set is composed of HTTP request logs that are small and contain many strings.

### Raw data

For operations, time per iteration; for size, bytes. Lower is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Borrow | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1013.0][bilrost] | <span title="encode">*432.19 µs\**</span> <span title="prepend">*414.11 µs\**</span> | 2.5276 ms | 905.03 µs | 804955 | 328941 | 284849 | 4.0841 ms |
| [bincode 2.0.1][bincode] | 347.47 µs | 2.2258 ms | 698.69 µs | 741295 | 303944 | 256422 | 3.6139 ms |
| [bincode 1.3.3][bincode1] | 550.19 µs | 2.0603 ms | 633.23 µs | 1045784 | 373127 | 311553 | 4.4415 ms |
| [bitcode 0.6.6][bitcode] | 146.16 µs | 1.4465 ms | 62.550 µs | 703710 | 288826 | 227322 | 2.3987 ms |
| [borsh 1.5.7][borsh] | 548.41 µs | 2.2823 ms | † | 885780 | 362204 | 286248 | 3.8074 ms |
| [capnp 0.21.1][capnp] | 520.24 µs | † | † | 1443216 | 513986 | 426532 | 6.0967 ms |
| cbor:<br> [cbor4ii 1.0.0][cbor4ii] | 630.96 µs | 4.9746 ms | 3.3727 ms | 1407835 | 403440 | 323561 | 4.6451 ms |
| cbor:<br> [ciborium 0.2.2][ciborium] | 4.0645 ms | 11.305 ms | † | 1407835 | 403440 | 323561 | 4.6715 ms |
| cbor:<br> [serde_cbor 0.11.2][serde_cbor] | 2.1269 ms | 4.8725 ms | 3.1526 ms | 1407835 | 403440 | 323561 | 4.7062 ms |
| [databuf 0.5.0][databuf] | 278.54 µs | 1.9923 ms | 673.36 µs | 765778 | 311715 | 263914 | 3.4704 ms |
| [dlhn 0.1.7][dlhn] | 743.99 µs | 2.5909 ms | † | 724953 | 301446 | 253056 | 3.1806 ms |
| [flatbuffers 25.2.10][flatbuffers] | 1.0553 ms | † | † | 1276368 | 468539 | 388381 | 4.7050 ms |
| [flexbuffers 25.2.10][flexbuffers] | 6.7486 ms | 7.3645 ms | 5.7793 ms | 1829756 | 714318 | 691541 | 8.4709 ms |
| json:<br> [serde_json 1.0.140][serde_json] | 3.6940 ms | 6.1769 ms | † | 1827461 | 470560 | 360727 | 5.4500 ms |
| json:<br> [simd-json 0.15.1][simd-json] | 2.0698 ms | 4.6976 ms | † | 1827461 | 470560 | 360727 | 5.4767 ms |
| messagepack:<br> [msgpacker 0.4.8][msgpacker] | 1.2012 ms | 2.5170 ms | † | 764996 | 315291 | 264212 | 3.5123 ms |
| messagepack:<br> [rmp-serde 1.3.0][rmp-serde] | 1.5017 ms | 3.0351 ms | 1.3956 ms | 784997 | 325384 | 277608 | 3.7170 ms |
| [minicbor 1.0.0][minicbor] | 773.76 µs | 2.9239 ms | 1.4059 ms | 817830 | 332671 | 284034 | 3.9466 ms |
| [nachricht-serde 0.4.0][nachricht-serde] | 5.2889 ms | 4.3376 ms | 2.8070 ms | 818669 | 332556 | 284797 | 3.9685 ms |
| [nanoserde 0.2.1][nanoserde] | 247.55 µs | 2.0661 ms | † | 1045784 | 373127 | 311553 | 4.2224 ms |
| [nibblecode 0.1.0][nibblecode] | 183.42 µs | † | † | 1011487 | 472519 | 403434 | 5.3505 ms |
| [postcard 1.1.1][postcard] | 432.89 µs | 2.1789 ms | 613.46 µs | 724953 | 302399 | 252968 | 3.1638 ms |
| [pot 3.0.1][pot] | 2.3776 ms | 6.3450 ms | 4.8357 ms | 971922 | 372513 | 303636 | 4.3038 ms |
| protobuf:<br> [prost 0.13.5][prost] | <span title="encode">*931.96 µs\**</span> <span title="populate + encode">*2.4113 ms\**</span> | 3.2829 ms | † | 884628 | 363130 | 314959 | 4.4125 ms |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*1.1883 ms\**</span> <span title="populate + encode">*2.9918 ms\**</span> | 3.7299 ms | † | 884628 | 363130 | 314959 | 4.3767 ms |
| [rkyv 0.8.10][rkyv] | 245.08 µs | <span title="unvalidated">*1.5332 ms\**</span> <span title="validated upfront with error">*1.9361 ms\**</span> | † | 1011488 | 393526 | 325965 | 4.5244 ms |
| [ron 0.10.1][ron] | 11.468 ms | 23.729 ms | 21.577 ms | 1607459 | 449158 | 349324 | 5.5605 ms |
| [savefile 0.18.6][savefile] | 191.15 µs | 2.1373 ms | † | 1045800 | 373139 | 311562 | 4.1583 ms |
| scale:<br> [parity-scale-codec 3.7.5][parity-scale-codec] | 652.58 µs | 2.3591 ms | † | 765778 | 311743 | 263822 | 3.4482 ms |
| [serde-brief 0.1.1][serde-brief] | 1.6752 ms | 4.9400 ms | 3.0994 ms | 1584946 | 413733 | 339964 | 4.8333 ms |
| [serde_bare 0.5.0][serde_bare] | 701.66 µs | 2.0499 ms | † | 765778 | 311715 | 263914 | 3.4641 ms |
| [speedy 0.8.7][speedy] | 199.78 µs | 1.7942 ms | 458.30 µs | 885780 | 362204 | 286248 | 3.8354 ms |
| [wincode 0.1.0][wincode] | 181.82 µs | 1.8651 ms | † | 1045784 | 373127 | 311553 | 4.1475 ms |
| [wiring 0.2.4][wiring] | 198.10 µs | 1.9496 ms | † | 1045784 | 337930 | 275808 | 3.7135 ms |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| [capnp 0.21.1][capnp] | <span title="validated on-demand with error">*86.110 ns\**</span> | <span title="validated on-demand with error">*171.63 µs\**</span> | ‡ |
| [flatbuffers 25.2.10][flatbuffers] | <span title="unvalidated">*2.4858 ns\**</span> <span title="validated upfront with error">*2.0773 ms\**</span> | <span title="unvalidated">*51.359 µs\**</span> <span title="validated upfront with error">*2.1460 ms\**</span> | ‡ |
| [nibblecode 0.1.0][nibblecode] | <span title="unvalidated">*1.2431 ns\**</span> <span title="validated upfront with error">*266.34 µs\**</span> | <span title="unvalidated">*10.458 µs\**</span> <span title="validated upfront with error">*277.24 µs\**</span> | <span title="unvalidated">*7.6966 µs\**</span> |
| [rkyv 0.8.10][rkyv] | <span title="unvalidated">*1.2428 ns\**</span> <span title="validated upfront with error">*392.97 µs\**</span> | <span title="unvalidated">*10.509 µs\**</span> <span title="validated upfront with error">*400.30 µs\**</span> | <span title="unvalidated">*7.5279 µs\**</span> |

### Comparison

Relative to best. Higher is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Borrow | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1013.0][bilrost] | <span title="encode">*33.82%\**</span> <span title="prepend">*35.29%\**</span> | 57.23% | 6.91% | 87.42% | 87.80% | 79.80% | 58.73% |
| [bincode 2.0.1][bincode] | 42.06% | 64.99% | 8.95% | 94.93% | 95.03% | 88.65% | 66.37% |
| [bincode 1.3.3][bincode1] | 26.57% | 70.21% | 9.88% | 67.29% | 77.41% | 72.96% | 54.01% |
| [bitcode 0.6.6][bitcode] | 100.00% | 100.00% | 100.00% | 100.00% | 100.00% | 100.00% | 100.00% |
| [borsh 1.5.7][borsh] | 26.65% | 63.38% | † | 79.45% | 79.74% | 79.41% | 63.00% |
| [capnp 0.21.1][capnp] | 28.09% | † | † | 48.76% | 56.19% | 53.30% | 39.34% |
| cbor:<br> [cbor4ii 1.0.0][cbor4ii] | 23.16% | 29.08% | 1.85% | 49.99% | 71.59% | 70.26% | 51.64% |
| cbor:<br> [ciborium 0.2.2][ciborium] | 3.60% | 12.80% | † | 49.99% | 71.59% | 70.26% | 51.35% |
| cbor:<br> [serde_cbor 0.11.2][serde_cbor] | 6.87% | 29.69% | 1.98% | 49.99% | 71.59% | 70.26% | 50.97% |
| [databuf 0.5.0][databuf] | 52.47% | 72.60% | 9.29% | 91.89% | 92.66% | 86.13% | 69.12% |
| [dlhn 0.1.7][dlhn] | 19.65% | 55.83% | † | 97.07% | 95.81% | 89.83% | 75.42% |
| [flatbuffers 25.2.10][flatbuffers] | 13.85% | † | † | 55.13% | 61.64% | 58.53% | 50.98% |
| [flexbuffers 25.2.10][flexbuffers] | 2.17% | 19.64% | 1.08% | 38.46% | 40.43% | 32.87% | 28.32% |
| json:<br> [serde_json 1.0.140][serde_json] | 3.96% | 23.42% | † | 38.51% | 61.38% | 63.02% | 44.01% |
| json:<br> [simd-json 0.15.1][simd-json] | 7.06% | 30.79% | † | 38.51% | 61.38% | 63.02% | 43.80% |
| messagepack:<br> [msgpacker 0.4.8][msgpacker] | 12.17% | 57.47% | † | 91.99% | 91.61% | 86.04% | 68.29% |
| messagepack:<br> [rmp-serde 1.3.0][rmp-serde] | 9.73% | 47.66% | 4.48% | 89.64% | 88.76% | 81.89% | 64.53% |
| [minicbor 1.0.0][minicbor] | 18.89% | 49.47% | 4.45% | 86.05% | 86.82% | 80.03% | 60.78% |
| [nachricht-serde 0.4.0][nachricht-serde] | 2.76% | 33.35% | 2.23% | 85.96% | 86.85% | 79.82% | 60.44% |
| [nanoserde 0.2.1][nanoserde] | 59.04% | 70.01% | † | 67.29% | 77.41% | 72.96% | 56.81% |
| [nibblecode 0.1.0][nibblecode] | 79.69% | † | † | 69.57% | 61.12% | 56.35% | 44.83% |
| [postcard 1.1.1][postcard] | 33.76% | 66.39% | 10.20% | 97.07% | 95.51% | 89.86% | 75.82% |
| [pot 3.0.1][pot] | 6.15% | 22.80% | 1.29% | 72.40% | 77.53% | 74.87% | 55.73% |
| protobuf:<br> [prost 0.13.5][prost] | <span title="encode">*15.68%\**</span> <span title="populate + encode">*6.06%\**</span> | 44.06% | † | 79.55% | 79.54% | 72.18% | 54.36% |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*12.30%\**</span> <span title="populate + encode">*4.89%\**</span> | 38.78% | † | 79.55% | 79.54% | 72.18% | 54.81% |
| [rkyv 0.8.10][rkyv] | 59.64% | <span title="unvalidated">*94.35%\**</span> <span title="validated upfront with error">*74.71%\**</span> | † | 69.57% | 73.39% | 69.74% | 53.02% |
| [ron 0.10.1][ron] | 1.27% | 6.10% | 0.29% | 43.78% | 64.30% | 65.07% | 43.14% |
| [savefile 0.18.6][savefile] | 76.46% | 67.68% | † | 67.29% | 77.40% | 72.96% | 57.68% |
| scale:<br> [parity-scale-codec 3.7.5][parity-scale-codec] | 22.40% | 61.32% | † | 91.89% | 92.65% | 86.16% | 69.56% |
| [serde-brief 0.1.1][serde-brief] | 8.72% | 29.28% | 2.02% | 44.40% | 69.81% | 66.87% | 49.63% |
| [serde_bare 0.5.0][serde_bare] | 20.83% | 70.56% | † | 91.89% | 92.66% | 86.13% | 69.24% |
| [speedy 0.8.7][speedy] | 73.16% | 80.62% | 13.65% | 79.45% | 79.74% | 79.41% | 62.54% |
| [wincode 0.1.0][wincode] | 80.39% | 77.56% | † | 67.29% | 77.41% | 72.96% | 57.83% |
| [wiring 0.2.4][wiring] | 73.78% | 74.19% | † | 67.29% | 85.47% | 82.42% | 64.59% |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| [capnp 0.21.1][capnp] | <span title="validated on-demand with error">*1.44%\**</span> | <span title="validated on-demand with error">*6.09%\**</span> | ‡ |
| [flatbuffers 25.2.10][flatbuffers] | <span title="unvalidated">*50.00%\**</span> <span title="validated upfront with error">*0.00%\**</span> | <span title="unvalidated">*20.36%\**</span> <span title="validated upfront with error">*0.49%\**</span> | ‡ |
| [nibblecode 0.1.0][nibblecode] | <span title="unvalidated">*99.98%\**</span> <span title="validated upfront with error">*0.00%\**</span> | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*3.77%\**</span> | <span title="unvalidated">*97.81%\**</span> |
| [rkyv 0.8.10][rkyv] | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*0.00%\**</span> | <span title="unvalidated">*99.51%\**</span> <span title="validated upfront with error">*2.61%\**</span> | <span title="unvalidated">*100.00%\**</span> |

## `mesh`

This data set is a single mesh. The mesh contains an array of triangles, each of which has three vertices and a normal vector.

### Raw data

For operations, time per iteration; for size, bytes. Lower is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1013.0][bilrost] | <span title="encode">*7.4175 ms\**</span> <span title="prepend">*8.9020 ms\**</span> | 7.7894 ms | 8625005 | 6443961 | 6231572 | 71.598 ms |
| [bincode 2.0.1][bincode] | 2.4159 ms | 983.39 µs | 6000005 | 5378497 | 5346882 | 8.6529 ms |
| [bincode 1.3.3][bincode1] | 5.8261 ms | 6.0075 ms | 6000008 | 5378500 | 5346908 | 9.1003 ms |
| [bitcode 0.6.6][bitcode] | 1.2660 ms | 798.13 µs | 6000006 | 5182295 | 4921841 | 13.230 ms |
| [borsh 1.5.7][borsh] | 6.2104 ms | 4.1387 ms | 6000004 | 5378496 | 5346866 | 8.4270 ms |
| [capnp 0.21.1][capnp] | 5.3046 ms | † | 14000088 | 7130367 | 6046182 | 81.359 ms |
| cbor:<br> [cbor4ii 1.0.0][cbor4ii] | 9.2319 ms | 49.150 ms | 13125016 | 7524114 | 6757437 | 91.144 ms |
| cbor:<br> [ciborium 0.2.2][ciborium] | 70.426 ms | 111.35 ms | 13122324 | 7524660 | 6759128 | 91.316 ms |
| cbor:<br> [serde_cbor 0.11.2][serde_cbor] | 34.319 ms | 40.957 ms | 13122324 | 7524660 | 6759128 | 90.910 ms |
| [databuf 0.5.0][databuf] | 2.4112 ms | 5.3430 ms | 6000003 | 5378495 | 5346897 | 8.5787 ms |
| [dlhn 0.1.7][dlhn] | 6.1886 ms | 6.0660 ms | 6000003 | 5378495 | 5346897 | 9.0524 ms |
| [flatbuffers 25.2.10][flatbuffers] | 938.65 µs | † | 6000024 | 5378434 | 5346878 | 8.6523 ms |
| [flexbuffers 25.2.10][flexbuffers] | 101.40 ms | 75.609 ms | 26609424 | 11901040 | 12486322 | 148.99 ms |
| json:<br> [serde_json 1.0.140][serde_json] | 86.898 ms | 98.352 ms | 26192883 | 9566084 | 8584671 | 157.08 ms |
| json:<br> [simd-json 0.15.1][simd-json] | 51.970 ms | 70.517 ms | 26192883 | 9566084 | 8584671 | 158.75 ms |
| messagepack:<br> [msgpacker 0.4.8][msgpacker] | 20.600 ms | 5.0246 ms | 7500005 | 6058442 | 6014500 | 10.807 ms |
| messagepack:<br> [rmp-serde 1.3.0][rmp-serde] | 18.481 ms | 16.701 ms | 8125006 | 6494876 | 6391037 | 68.637 ms |
| [minicbor 1.0.0][minicbor] | 6.0845 ms | 11.622 ms | 8125006 | 6494907 | 6390894 | 72.106 ms |
| [nachricht-serde 0.4.0][nachricht-serde] | 127.20 ms | 29.596 ms | 8125037 | 6493484 | 6386940 | 75.678 ms |
| [nanoserde 0.2.1][nanoserde] | 1.1113 ms | 945.61 µs | 6000008 | 5378500 | 5346908 | 8.4529 ms |
| [nibblecode 0.1.0][nibblecode] | 202.18 µs | † | 6000008 | 5378500 | 5346908 | 8.4981 ms |
| [postcard 1.1.1][postcard] | 477.81 µs | 1.1626 ms | 6000003 | 5378495 | 5346897 | 8.5457 ms |
| [pot 3.0.1][pot] | 37.611 ms | 70.479 ms | 10122342 | 6814618 | 6852252 | 81.975 ms |
| protobuf:<br> [prost 0.13.5][prost] | <span title="encode">*7.7917 ms\**</span> <span title="populate + encode">*8.4428 ms\**</span> | 14.677 ms | 8750000 | 6665735 | 6421877 | 73.807 ms |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*14.504 ms\**</span> <span title="populate + encode">*30.853 ms\**</span> | 29.377 ms | 8750000 | 6665735 | 6421877 | 79.176 ms |
| [rkyv 0.8.10][rkyv] | 153.96 µs | <span title="unvalidated">*151.29 µs\**</span> <span title="validated upfront with error">*151.15 µs\**</span> | 6000008 | 5378500 | 5346872 | 8.3871 ms |
| [ron 0.10.1][ron] | 168.61 ms | 520.74 ms | 22192885 | 8970395 | 8137334 | 149.03 ms |
| [savefile 0.18.6][savefile] | 148.38 µs | 203.57 µs | 6000024 | 5378519 | 5346896 | 9.3001 ms |
| scale:<br> [parity-scale-codec 3.7.5][parity-scale-codec] | 4.8463 ms | 4.2708 ms | 6000004 | 5378496 | 5346866 | 8.4651 ms |
| [serde-brief 0.1.1][serde-brief] | 23.011 ms | 36.137 ms | 15750015 | 8024540 | 6813667 | 91.745 ms |
| [serde_bare 0.5.0][serde_bare] | 5.9383 ms | 4.0365 ms | 6000003 | 5378495 | 5346897 | 8.4987 ms |
| [speedy 0.8.7][speedy] | 200.38 µs | 201.16 µs | 6000004 | 5378496 | 5346866 | 8.3497 ms |
| [wiring 0.2.4][wiring] | 201.72 µs | 338.00 µs | 6000008 | 5378952 | 5346905 | 8.6701 ms |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| [capnp 0.21.1][capnp] | <span title="validated on-demand with error">*112.91 ns\**</span> | <span title="validated on-demand with error">*2.2513 ms\**</span> | ‡ |
| [flatbuffers 25.2.10][flatbuffers] | <span title="unvalidated">*2.4866 ns\**</span> <span title="validated upfront with error">*47.165 ns\**</span> | <span title="unvalidated">*77.730 µs\**</span> <span title="validated upfront with error">*77.775 µs\**</span> | ‡ |
| [nibblecode 0.1.0][nibblecode] | <span title="unvalidated">*1.2431 ns\**</span> <span title="validated upfront with error">*1.8645 ns\**</span> | <span title="unvalidated">*38.839 µs\**</span> <span title="validated upfront with error">*38.833 µs\**</span> | <span title="unvalidated">*100.62 µs\**</span> |
| [rkyv 0.8.10][rkyv] | <span title="unvalidated">*1.2439 ns\**</span> <span title="validated upfront with error">*5.6038 ns\**</span> | <span title="unvalidated">*38.877 µs\**</span> <span title="validated upfront with error">*38.858 µs\**</span> | <span title="unvalidated">*77.349 µs\**</span> |

### Comparison

Relative to best. Higher is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1013.0][bilrost] | <span title="encode">*2.00%\**</span> <span title="prepend">*1.67%\**</span> | 1.94% | 69.57% | 80.42% | 78.98% | 11.66% |
| [bincode 2.0.1][bincode] | 6.14% | 15.37% | 100.00% | 96.35% | 92.05% | 96.50% |
| [bincode 1.3.3][bincode1] | 2.55% | 2.52% | 100.00% | 96.35% | 92.05% | 91.75% |
| [bitcode 0.6.6][bitcode] | 11.72% | 18.94% | 100.00% | 100.00% | 100.00% | 63.11% |
| [borsh 1.5.7][borsh] | 2.39% | 3.65% | 100.00% | 96.35% | 92.05% | 99.08% |
| [capnp 0.21.1][capnp] | 2.80% | † | 42.86% | 72.68% | 81.40% | 10.26% |
| cbor:<br> [cbor4ii 1.0.0][cbor4ii] | 1.61% | 0.31% | 45.71% | 68.88% | 72.84% | 9.16% |
| cbor:<br> [ciborium 0.2.2][ciborium] | 0.21% | 0.14% | 45.72% | 68.87% | 72.82% | 9.14% |
| cbor:<br> [serde_cbor 0.11.2][serde_cbor] | 0.43% | 0.37% | 45.72% | 68.87% | 72.82% | 9.18% |
| [databuf 0.5.0][databuf] | 6.15% | 2.83% | 100.00% | 96.35% | 92.05% | 97.33% |
| [dlhn 0.1.7][dlhn] | 2.40% | 2.49% | 100.00% | 96.35% | 92.05% | 92.24% |
| [flatbuffers 25.2.10][flatbuffers] | 15.81% | † | 100.00% | 96.35% | 92.05% | 96.50% |
| [flexbuffers 25.2.10][flexbuffers] | 0.15% | 0.20% | 22.55% | 43.54% | 39.42% | 5.60% |
| json:<br> [serde_json 1.0.140][serde_json] | 0.17% | 0.15% | 22.91% | 54.17% | 57.33% | 5.32% |
| json:<br> [simd-json 0.15.1][simd-json] | 0.29% | 0.21% | 22.91% | 54.17% | 57.33% | 5.26% |
| messagepack:<br> [msgpacker 0.4.8][msgpacker] | 0.72% | 3.01% | 80.00% | 85.54% | 81.83% | 77.26% |
| messagepack:<br> [rmp-serde 1.3.0][rmp-serde] | 0.80% | 0.91% | 73.85% | 79.79% | 77.01% | 12.17% |
| [minicbor 1.0.0][minicbor] | 2.44% | 1.30% | 73.85% | 79.79% | 77.01% | 11.58% |
| [nachricht-serde 0.4.0][nachricht-serde] | 0.12% | 0.51% | 73.85% | 79.81% | 77.06% | 11.03% |
| [nanoserde 0.2.1][nanoserde] | 13.35% | 15.98% | 100.00% | 96.35% | 92.05% | 98.78% |
| [nibblecode 0.1.0][nibblecode] | 73.39% | † | 100.00% | 96.35% | 92.05% | 98.25% |
| [postcard 1.1.1][postcard] | 31.05% | 13.00% | 100.00% | 96.35% | 92.05% | 97.71% |
| [pot 3.0.1][pot] | 0.39% | 0.21% | 59.27% | 76.05% | 71.83% | 10.19% |
| protobuf:<br> [prost 0.13.5][prost] | <span title="encode">*1.90%\**</span> <span title="populate + encode">*1.76%\**</span> | 1.03% | 68.57% | 77.75% | 76.64% | 11.31% |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*1.02%\**</span> <span title="populate + encode">*0.48%\**</span> | 0.51% | 68.57% | 77.75% | 76.64% | 10.55% |
| [rkyv 0.8.10][rkyv] | 96.38% | <span title="unvalidated">*99.91%\**</span> <span title="validated upfront with error">*100.00%\**</span> | 100.00% | 96.35% | 92.05% | 99.55% |
| [ron 0.10.1][ron] | 0.09% | 0.03% | 27.04% | 57.77% | 60.48% | 5.60% |
| [savefile 0.18.6][savefile] | 100.00% | 74.25% | 100.00% | 96.35% | 92.05% | 89.78% |
| scale:<br> [parity-scale-codec 3.7.5][parity-scale-codec] | 3.06% | 3.54% | 100.00% | 96.35% | 92.05% | 98.64% |
| [serde-brief 0.1.1][serde-brief] | 0.64% | 0.42% | 38.10% | 64.58% | 72.23% | 9.10% |
| [serde_bare 0.5.0][serde_bare] | 2.50% | 3.74% | 100.00% | 96.35% | 92.05% | 98.25% |
| [speedy 0.8.7][speedy] | 74.05% | 75.14% | 100.00% | 96.35% | 92.05% | 100.00% |
| [wiring 0.2.4][wiring] | 73.56% | 44.72% | 100.00% | 96.34% | 92.05% | 96.30% |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| [capnp 0.21.1][capnp] | <span title="validated on-demand with error">*1.10%\**</span> | <span title="validated on-demand with error">*1.72%\**</span> | ‡ |
| [flatbuffers 25.2.10][flatbuffers] | <span title="unvalidated">*49.99%\**</span> <span title="validated upfront with error">*2.64%\**</span> | <span title="unvalidated">*49.96%\**</span> <span title="validated upfront with error">*49.93%\**</span> | ‡ |
| [nibblecode 0.1.0][nibblecode] | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*66.67%\**</span> | <span title="unvalidated">*99.98%\**</span> <span title="validated upfront with error">*100.00%\**</span> | <span title="unvalidated">*76.87%\**</span> |
| [rkyv 0.8.10][rkyv] | <span title="unvalidated">*99.94%\**</span> <span title="validated upfront with error">*22.18%\**</span> | <span title="unvalidated">*99.89%\**</span> <span title="validated upfront with error">*99.94%\**</span> | <span title="unvalidated">*100.00%\**</span> |

## `minecraft_savedata`

This data set is composed of Minecraft player saves that contain highly structured data.

### Raw data

For operations, time per iteration; for size, bytes. Lower is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Borrow | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1013.0][bilrost] | <span title="encode">*879.47 µs\**</span> <span title="prepend">*783.26 µs\**</span> | 3.0999 ms | 1.7142 ms | 489348 | 281173 | 249360 | 2.6240 ms |
| [bincode 2.0.1][bincode] | 323.80 µs | 1.8417 ms | 818.80 µs | 367413 | 221291 | 206242 | 2.0254 ms |
| [bincode 1.3.3][bincode1] | 594.27 µs | 1.8128 ms | 855.15 µs | 569975 | 240525 | 231884 | 2.4406 ms |
| [bitcode 0.6.6][bitcode] | 129.10 µs | 1.2440 ms | 171.32 µs | 327688 | 200947 | 182040 | 740.53 µs |
| [borsh 1.5.7][borsh] | 546.94 µs | 1.9698 ms | † | 446595 | 234236 | 209834 | 2.0627 ms |
| [capnp 0.21.1][capnp] | 451.38 µs | † | † | 803896 | 335606 | 280744 | 3.5141 ms |
| cbor:<br> [cbor4ii 1.0.0][cbor4ii] | 741.79 µs | 4.5194 ms | 3.3798 ms | 1109831 | 344745 | 274333 | 3.4110 ms |
| cbor:<br> [ciborium 0.2.2][ciborium] | 3.7377 ms | 10.080 ms | † | 1109821 | 344751 | 274345 | 3.4160 ms |
| cbor:<br> [serde_cbor 0.11.2][serde_cbor] | 1.8845 ms | 4.7369 ms | 3.4962 ms | 1109821 | 344751 | 274345 | 3.4299 ms |
| [databuf 0.5.0][databuf] | 310.76 µs | 1.7056 ms | 781.06 µs | 356311 | 213062 | 198403 | 1.9292 ms |
| [dlhn 0.1.7][dlhn] | 785.54 µs | 2.5815 ms | † | 366496 | 220600 | 205586 | 2.0424 ms |
| [flatbuffers 25.2.10][flatbuffers] | 3.1905 ms | † | † | 849472 | 347816 | 294871 | 3.4203 ms |
| [flexbuffers 25.2.10][flexbuffers] | 8.1362 ms | 6.8148 ms | 5.6044 ms | 1187688 | 557642 | 553730 | 6.1700 ms |
| json:<br> [serde_json 1.0.140][serde_json] | 3.6747 ms | 7.0928 ms | † | 1623191 | 466527 | 359157 | 5.8281 ms |
| json:<br> [simd-json 0.15.1][simd-json] | 2.2113 ms | 4.6611 ms | † | 1623191 | 466527 | 359157 | 5.6952 ms |
| messagepack:<br> [msgpacker 0.4.8][msgpacker] | 916.37 µs | 2.8240 ms | † | 391251 | 236877 | 220395 | 2.1590 ms |
| messagepack:<br> [rmp-serde 1.3.0][rmp-serde] | 1.5225 ms | 2.9441 ms | 1.6696 ms | 424533 | 245214 | 226077 | 2.2190 ms |
| [minicbor 1.0.0][minicbor] | 554.78 µs | 3.4285 ms | 1.8967 ms | 428773 | 249857 | 228630 | 2.2462 ms |
| [nachricht-serde 0.4.0][nachricht-serde] | 5.0002 ms | 4.1221 ms | 3.0448 ms | 449745 | 252432 | 230965 | 2.2837 ms |
| [nanoserde 0.2.1][nanoserde] | 273.32 µs | 1.9306 ms | † | 567975 | 239930 | 231872 | 2.5434 ms |
| [nibblecode 0.1.0][nibblecode] | 180.27 µs | † | † | 603928 | 430215 | 406792 | 3.5542 ms |
| [postcard 1.1.1][postcard] | 448.27 µs | 2.0874 ms | 800.12 µs | 367489 | 221913 | 207244 | 2.0405 ms |
| [pot 3.0.1][pot] | 2.4060 ms | 6.0692 ms | 5.0612 ms | 599125 | 299158 | 247675 | 2.7383 ms |
| protobuf:<br> [prost 0.13.5][prost] | <span title="encode">*1.2715 ms\**</span> <span title="populate + encode">*2.9647 ms\**</span> | 3.4649 ms | † | 596811 | 305319 | 268737 | 2.9857 ms |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*1.0617 ms\**</span> <span title="populate + encode">*3.0214 ms\**</span> | 3.7484 ms | † | 596811 | 305319 | 268737 | 2.9783 ms |
| [rkyv 0.8.10][rkyv] | 348.63 µs | <span title="unvalidated">*1.4713 ms\**</span> <span title="validated upfront with error">*1.8438 ms\**</span> | † | 603776 | 254776 | 219421 | 2.3335 ms |
| [ron 0.10.1][ron] | 7.6742 ms | 25.089 ms | 23.311 ms | 1465223 | 434935 | 342907 | 5.5503 ms |
| [savefile 0.18.6][savefile] | 210.90 µs | 1.8163 ms | † | 566991 | 239362 | 231478 | 2.4923 ms |
| scale:<br> [parity-scale-codec 3.7.5][parity-scale-codec] | 616.62 µs | 2.0785 ms | † | 356311 | 212976 | 198423 | 1.9304 ms |
| [serde-brief 0.1.1][serde-brief] | 1.3456 ms | 5.2714 ms | 3.6926 ms | 1276014 | 373898 | 293384 | 3.5954 ms |
| [serde_bare 0.5.0][serde_bare] | 748.81 µs | 2.3148 ms | † | 356311 | 213062 | 198403 | 2.1434 ms |
| [speedy 0.8.7][speedy] | 259.36 µs | 1.6066 ms | 576.72 µs | 449595 | 234970 | 210192 | 2.1437 ms |
| [wiring 0.2.4][wiring] | 186.68 µs | 1.8391 ms | † | 566975 | 247810 | 225086 | 2.5022 ms |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| [capnp 0.21.1][capnp] | <span title="validated on-demand with error">*82.489 ns\**</span> | <span title="validated on-demand with error">*420.56 ns\**</span> | ‡ |
| [flatbuffers 25.2.10][flatbuffers] | <span title="unvalidated">*2.4855 ns\**</span> <span title="validated upfront with error">*2.4177 ms\**</span> | <span title="unvalidated">*1.4237 µs\**</span> <span title="validated upfront with error">*2.4191 ms\**</span> | ‡ |
| [nibblecode 0.1.0][nibblecode] | <span title="unvalidated">*1.2429 ns\**</span> <span title="validated upfront with error">*259.05 µs\**</span> | <span title="unvalidated">*156.04 ns\**</span> <span title="validated upfront with error">*263.26 µs\**</span> | <span title="unvalidated">*743.24 ns\**</span> |
| [rkyv 0.8.10][rkyv] | <span title="unvalidated">*1.2431 ns\**</span> <span title="validated upfront with error">*355.96 µs\**</span> | <span title="unvalidated">*155.96 ns\**</span> <span title="validated upfront with error">*350.94 µs\**</span> | <span title="unvalidated">*754.54 ns\**</span> |

### Comparison

Relative to best. Higher is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Borrow | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1013.0][bilrost] | <span title="encode">*14.68%\**</span> <span title="prepend">*16.48%\**</span> | 40.13% | 9.99% | 66.96% | 71.47% | 73.00% | 28.22% |
| [bincode 2.0.1][bincode] | 39.87% | 67.55% | 20.92% | 89.19% | 90.81% | 88.27% | 36.56% |
| [bincode 1.3.3][bincode1] | 21.72% | 68.62% | 20.03% | 57.49% | 83.55% | 78.50% | 30.34% |
| [bitcode 0.6.6][bitcode] | 100.00% | 100.00% | 100.00% | 100.00% | 100.00% | 100.00% | 100.00% |
| [borsh 1.5.7][borsh] | 23.60% | 63.15% | † | 73.37% | 85.79% | 86.75% | 35.90% |
| [capnp 0.21.1][capnp] | 28.60% | † | † | 40.76% | 59.88% | 64.84% | 21.07% |
| cbor:<br> [cbor4ii 1.0.0][cbor4ii] | 17.40% | 27.53% | 5.07% | 29.53% | 58.29% | 66.36% | 21.71% |
| cbor:<br> [ciborium 0.2.2][ciborium] | 3.45% | 12.34% | † | 29.53% | 58.29% | 66.35% | 21.68% |
| cbor:<br> [serde_cbor 0.11.2][serde_cbor] | 6.85% | 26.26% | 4.90% | 29.53% | 58.29% | 66.35% | 21.59% |
| [databuf 0.5.0][databuf] | 41.54% | 72.94% | 21.93% | 91.97% | 94.31% | 91.75% | 38.39% |
| [dlhn 0.1.7][dlhn] | 16.43% | 48.19% | † | 89.41% | 91.09% | 88.55% | 36.26% |
| [flatbuffers 25.2.10][flatbuffers] | 4.05% | † | † | 38.58% | 57.77% | 61.74% | 21.65% |
| [flexbuffers 25.2.10][flexbuffers] | 1.59% | 18.25% | 3.06% | 27.59% | 36.04% | 32.88% | 12.00% |
| json:<br> [serde_json 1.0.140][serde_json] | 3.51% | 17.54% | † | 20.19% | 43.07% | 50.69% | 12.71% |
| json:<br> [simd-json 0.15.1][simd-json] | 5.84% | 26.69% | † | 20.19% | 43.07% | 50.69% | 13.00% |
| messagepack:<br> [msgpacker 0.4.8][msgpacker] | 14.09% | 44.05% | † | 83.75% | 84.83% | 82.60% | 34.30% |
| messagepack:<br> [rmp-serde 1.3.0][rmp-serde] | 8.48% | 42.25% | 10.26% | 77.19% | 81.95% | 80.52% | 33.37% |
| [minicbor 1.0.0][minicbor] | 23.27% | 36.28% | 9.03% | 76.42% | 80.42% | 79.62% | 32.97% |
| [nachricht-serde 0.4.0][nachricht-serde] | 2.58% | 30.18% | 5.63% | 72.86% | 79.60% | 78.82% | 32.43% |
| [nanoserde 0.2.1][nanoserde] | 47.23% | 64.44% | † | 57.69% | 83.75% | 78.51% | 29.12% |
| [nibblecode 0.1.0][nibblecode] | 71.61% | † | † | 54.26% | 46.71% | 44.75% | 20.84% |
| [postcard 1.1.1][postcard] | 28.80% | 59.60% | 21.41% | 89.17% | 90.55% | 87.84% | 36.29% |
| [pot 3.0.1][pot] | 5.37% | 20.50% | 3.38% | 54.69% | 67.17% | 73.50% | 27.04% |
| protobuf:<br> [prost 0.13.5][prost] | <span title="encode">*10.15%\**</span> <span title="populate + encode">*4.35%\**</span> | 35.90% | † | 54.91% | 65.82% | 67.74% | 24.80% |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*12.16%\**</span> <span title="populate + encode">*4.27%\**</span> | 33.19% | † | 54.91% | 65.82% | 67.74% | 24.86% |
| [rkyv 0.8.10][rkyv] | 37.03% | <span title="unvalidated">*84.55%\**</span> <span title="validated upfront with error">*67.47%\**</span> | † | 54.27% | 78.87% | 82.96% | 31.73% |
| [ron 0.10.1][ron] | 1.68% | 4.96% | 0.73% | 22.36% | 46.20% | 53.09% | 13.34% |
| [savefile 0.18.6][savefile] | 61.21% | 68.49% | † | 57.79% | 83.95% | 78.64% | 29.71% |
| scale:<br> [parity-scale-codec 3.7.5][parity-scale-codec] | 20.94% | 59.85% | † | 91.97% | 94.35% | 91.74% | 38.36% |
| [serde-brief 0.1.1][serde-brief] | 9.59% | 23.60% | 4.64% | 25.68% | 53.74% | 62.05% | 20.60% |
| [serde_bare 0.5.0][serde_bare] | 17.24% | 53.74% | † | 91.97% | 94.31% | 91.75% | 34.55% |
| [speedy 0.8.7][speedy] | 49.78% | 77.43% | 29.71% | 72.89% | 85.52% | 86.61% | 34.54% |
| [wiring 0.2.4][wiring] | 69.16% | 67.64% | † | 57.80% | 81.09% | 80.88% | 29.60% |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| [capnp 0.21.1][capnp] | <span title="validated on-demand with error">*1.51%\**</span> | <span title="validated on-demand with error">*37.08%\**</span> | ‡ |
| [flatbuffers 25.2.10][flatbuffers] | <span title="unvalidated">*50.01%\**</span> <span title="validated upfront with error">*0.00%\**</span> | <span title="unvalidated">*10.95%\**</span> <span title="validated upfront with error">*0.01%\**</span> | ‡ |
| [nibblecode 0.1.0][nibblecode] | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*0.00%\**</span> | <span title="unvalidated">*99.95%\**</span> <span title="validated upfront with error">*0.06%\**</span> | <span title="unvalidated">*100.00%\**</span> |
| [rkyv 0.8.10][rkyv] | <span title="unvalidated">*99.98%\**</span> <span title="validated upfront with error">*0.00%\**</span> | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*0.04%\**</span> | <span title="unvalidated">*98.50%\**</span> |

## `mk48`

This data set is composed of mk48.io game updates that contain data with many exploitable patterns and invariants.

### Raw data

For operations, time per iteration; for size, bytes. Lower is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1013.0][bilrost] | <span title="encode">*4.5698 ms\**</span> <span title="prepend">*2.6540 ms\**</span> | 8.5258 ms | 1704643 | 1294259 | 1245668 | 12.078 ms |
| [bincode 2.0.1][bincode] | 1.2191 ms | 4.4859 ms | 1406257 | 1117802 | 1062438 | 10.438 ms |
| [bincode 1.3.3][bincode1] | 4.0176 ms | 4.2061 ms | 1854234 | 1141994 | 1048745 | 10.463 ms |
| [bitcode 0.6.6][bitcode] | 725.12 µs | 2.3254 ms | 971318 | 878034 | 850340 | 2.9668 ms |
| [borsh 1.5.7][borsh] | 2.8904 ms | 2.8864 ms | 1521989 | 1108471 | 1038528 | 10.000 ms |
| [capnp 0.21.1][capnp] | 2.2756 ms | † | 2724288 | 1546992 | 1239111 | 14.395 ms |
| cbor:<br> [cbor4ii 1.0.0][cbor4ii] | 3.0034 ms | 18.507 ms | 6012539 | 1695215 | 1464951 | 21.553 ms |
| cbor:<br> [ciborium 0.2.2][ciborium] | 23.465 ms | 55.846 ms | 6012373 | 1695146 | 1465025 | 21.451 ms |
| cbor:<br> [serde_cbor 0.11.2][serde_cbor] | 10.494 ms | 20.465 ms | 6012373 | 1695146 | 1465025 | 21.167 ms |
| [databuf 0.5.0][databuf] | 1.2941 ms | 3.8857 ms | 1319999 | 1062631 | 1008334 | 8.9964 ms |
| [dlhn 0.1.7][dlhn] | 5.0054 ms | 6.3595 ms | 1311281 | 1077520 | 1046095 | 8.8752 ms |
| [flatbuffers 25.2.10][flatbuffers] | 4.7997 ms | † | 2325620 | 1439185 | 1268060 | 13.685 ms |
| [flexbuffers 25.2.10][flexbuffers] | 39.800 ms | 34.880 ms | 5352680 | 2658295 | 2777967 | 34.644 ms |
| json:<br> [serde_json 1.0.140][serde_json] | 20.635 ms | 32.365 ms | 9390461 | 2391679 | 1842767 | 34.378 ms |
| json:<br> [simd-json 0.15.1][simd-json] | 11.697 ms | 26.484 ms | 9390461 | 2391679 | 1842767 | 34.941 ms |
| messagepack:<br> [msgpacker 0.4.8][msgpacker] | 2.3513 ms | 6.2006 ms | 1458773 | 1156055 | 1137788 | 10.055 ms |
| messagepack:<br> [rmp-serde 1.3.0][rmp-serde] | 10.345 ms | 10.988 ms | 1745322 | 1261627 | 1228923 | 11.828 ms |
| [minicbor 1.0.0][minicbor] | 2.4479 ms | 11.242 ms | 1777386 | 1276218 | 1252558 | 12.782 ms |
| [nachricht-serde 0.4.0][nachricht-serde] | 29.583 ms | 18.368 ms | 1770060 | 1277755 | 1263362 | 13.069 ms |
| [nanoserde 0.2.1][nanoserde] | 1.3140 ms | 2.8487 ms | 1812404 | 1134820 | 1053109 | 10.927 ms |
| [nibblecode 0.1.0][nibblecode] | 509.38 µs | † | 2075936 | 1558720 | 1452906 | 14.290 ms |
| [postcard 1.1.1][postcard] | 1.8906 ms | 4.1337 ms | 1311281 | 1083900 | 1041434 | 9.1220 ms |
| [pot 3.0.1][pot] | 14.268 ms | 31.126 ms | 2604812 | 1482233 | 1298928 | 16.297 ms |
| protobuf:<br> [prost 0.13.5][prost] | <span title="encode">*5.4452 ms\**</span> <span title="populate + encode">*9.6424 ms\**</span> | 8.9610 ms | 1859886 | 1338076 | 1295351 | 12.483 ms |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*5.7307 ms\**</span> <span title="populate + encode">*13.139 ms\**</span> | 12.199 ms | 1859886 | 1338076 | 1295351 | 13.352 ms |
| [rkyv 0.8.10][rkyv] | 1.0167 ms | <span title="unvalidated">*2.1825 ms\**</span> <span title="validated upfront with error">*2.6282 ms\**</span> | 2075936 | 1383779 | 1210377 | 13.073 ms |
| [ron 0.10.1][ron] | 40.807 ms | 155.75 ms | 8677703 | 2233642 | 1826180 | 34.476 ms |
| [savefile 0.18.6][savefile] | 829.27 µs | 2.7620 ms | 1791505 | 1128012 | 1051153 | 10.366 ms |
| scale:<br> [parity-scale-codec 3.7.5][parity-scale-codec] | 3.1346 ms | 3.3499 ms | 1319999 | 1064380 | 1010708 | 9.2462 ms |
| [serde-brief 0.1.1][serde-brief] | 6.8741 ms | 21.670 ms | 6951772 | 1796265 | 1567819 | 23.828 ms |
| [serde_bare 0.5.0][serde_bare] | 4.8500 ms | 4.8310 ms | 1319999 | 1062645 | 1008349 | 8.8358 ms |
| [speedy 0.8.7][speedy] | 770.77 µs | 2.5682 ms | 1584734 | 1119837 | 1037992 | 10.177 ms |
| [wiring 0.2.4][wiring] | 671.70 µs | 2.8196 ms | 1791489 | 1156963 | 1082815 | 10.602 ms |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| [capnp 0.21.1][capnp] | <span title="validated on-demand with error">*85.730 ns\**</span> | <span title="validated on-demand with error">*721.33 ns\**</span> | ‡ |
| [flatbuffers 25.2.10][flatbuffers] | <span title="unvalidated">*2.4855 ns\**</span> <span title="validated upfront with error">*5.6692 ms\**</span> | <span title="unvalidated">*2.7698 µs\**</span> <span title="validated upfront with error">*5.6825 ms\**</span> | ‡ |
| [nibblecode 0.1.0][nibblecode] | <span title="unvalidated">*1.2433 ns\**</span> <span title="validated upfront with error">*366.38 µs\**</span> | <span title="unvalidated">*376.60 ns\**</span> <span title="validated upfront with error">*367.25 µs\**</span> | <span title="unvalidated">*237.16 ns\**</span> |
| [rkyv 0.8.10][rkyv] | <span title="unvalidated">*1.2428 ns\**</span> <span title="validated upfront with error">*440.36 µs\**</span> | <span title="unvalidated">*384.77 ns\**</span> <span title="validated upfront with error">*440.83 µs\**</span> | <span title="unvalidated">*233.78 ns\**</span> |

### Comparison

Relative to best. Higher is better.

#### Serialize / deserialize speed and size

| Crate | Serialize | Deserialize | Size | Zlib | Zstd | Zstd Time |
|---|--:|--:|--:|--:|--:|--:|
| [bilrost 0.1013.0][bilrost] | <span title="encode">*11.15%\**</span> <span title="prepend">*19.19%\**</span> | 25.60% | 56.98% | 67.84% | 68.26% | 24.56% |
| [bincode 2.0.1][bincode] | 41.78% | 48.65% | 69.07% | 78.55% | 80.04% | 28.42% |
| [bincode 1.3.3][bincode1] | 12.68% | 51.89% | 52.38% | 76.89% | 81.08% | 28.36% |
| [bitcode 0.6.6][bitcode] | 70.25% | 93.85% | 100.00% | 100.00% | 100.00% | 100.00% |
| [borsh 1.5.7][borsh] | 17.62% | 75.61% | 63.82% | 79.21% | 81.88% | 29.67% |
| [capnp 0.21.1][capnp] | 22.38% | † | 35.65% | 56.76% | 68.63% | 20.61% |
| cbor:<br> [cbor4ii 1.0.0][cbor4ii] | 16.96% | 11.79% | 16.15% | 51.79% | 58.05% | 13.76% |
| cbor:<br> [ciborium 0.2.2][ciborium] | 2.17% | 3.91% | 16.16% | 51.80% | 58.04% | 13.83% |
| cbor:<br> [serde_cbor 0.11.2][serde_cbor] | 4.85% | 10.66% | 16.16% | 51.80% | 58.04% | 14.02% |
| [databuf 0.5.0][databuf] | 39.36% | 56.17% | 73.58% | 82.63% | 84.33% | 32.98% |
| [dlhn 0.1.7][dlhn] | 10.18% | 34.32% | 74.07% | 81.49% | 81.29% | 33.43% |
| [flatbuffers 25.2.10][flatbuffers] | 10.61% | † | 41.77% | 61.01% | 67.06% | 21.68% |
| [flexbuffers 25.2.10][flexbuffers] | 1.28% | 6.26% | 18.15% | 33.03% | 30.61% | 8.56% |
| json:<br> [serde_json 1.0.140][serde_json] | 2.47% | 6.74% | 10.34% | 36.71% | 46.14% | 8.63% |
| json:<br> [simd-json 0.15.1][simd-json] | 4.35% | 8.24% | 10.34% | 36.71% | 46.14% | 8.49% |
| messagepack:<br> [msgpacker 0.4.8][msgpacker] | 21.66% | 35.20% | 66.58% | 75.95% | 74.74% | 29.51% |
| messagepack:<br> [rmp-serde 1.3.0][rmp-serde] | 4.92% | 19.86% | 55.65% | 69.60% | 69.19% | 25.08% |
| [minicbor 1.0.0][minicbor] | 20.81% | 19.41% | 54.65% | 68.80% | 67.89% | 23.21% |
| [nachricht-serde 0.4.0][nachricht-serde] | 1.72% | 11.88% | 54.87% | 68.72% | 67.31% | 22.70% |
| [nanoserde 0.2.1][nanoserde] | 38.77% | 76.61% | 53.59% | 77.37% | 80.75% | 27.15% |
| [nibblecode 0.1.0][nibblecode] | 100.00% | † | 46.79% | 56.33% | 58.53% | 20.76% |
| [postcard 1.1.1][postcard] | 26.94% | 52.80% | 74.07% | 81.01% | 81.65% | 32.52% |
| [pot 3.0.1][pot] | 3.57% | 7.01% | 37.29% | 59.24% | 65.46% | 18.20% |
| protobuf:<br> [prost 0.13.5][prost] | <span title="encode">*9.35%\**</span> <span title="populate + encode">*5.28%\**</span> | 24.36% | 52.22% | 65.62% | 65.65% | 23.77% |
| protobuf:<br> [protobuf 3.7.2][protobuf] | <span title="encode">*8.89%\**</span> <span title="populate + encode">*3.88%\**</span> | 17.89% | 52.22% | 65.62% | 65.65% | 22.22% |
| [rkyv 0.8.10][rkyv] | 50.10% | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*83.04%\**</span> | 46.79% | 63.45% | 70.25% | 22.69% |
| [ron 0.10.1][ron] | 1.25% | 1.40% | 11.19% | 39.31% | 46.56% | 8.61% |
| [savefile 0.18.6][savefile] | 61.43% | 79.02% | 54.22% | 77.84% | 80.90% | 28.62% |
| scale:<br> [parity-scale-codec 3.7.5][parity-scale-codec] | 16.25% | 65.15% | 73.58% | 82.49% | 84.13% | 32.09% |
| [serde-brief 0.1.1][serde-brief] | 7.41% | 10.07% | 13.97% | 48.88% | 54.24% | 12.45% |
| [serde_bare 0.5.0][serde_bare] | 10.50% | 45.18% | 73.58% | 82.63% | 84.33% | 33.58% |
| [speedy 0.8.7][speedy] | 66.09% | 84.98% | 61.29% | 78.41% | 81.92% | 29.15% |
| [wiring 0.2.4][wiring] | 75.83% | 77.40% | 54.22% | 75.89% | 78.53% | 27.98% |

#### Zero-copy deserialization speed

| Crate | Access | Read | Update |
|---|--:|--:|--:|
| [capnp 0.21.1][capnp] | <span title="validated on-demand with error">*1.45%\**</span> | <span title="validated on-demand with error">*52.21%\**</span> | ‡ |
| [flatbuffers 25.2.10][flatbuffers] | <span title="unvalidated">*50.00%\**</span> <span title="validated upfront with error">*0.00%\**</span> | <span title="unvalidated">*13.60%\**</span> <span title="validated upfront with error">*0.01%\**</span> | ‡ |
| [nibblecode 0.1.0][nibblecode] | <span title="unvalidated">*99.96%\**</span> <span title="validated upfront with error">*0.00%\**</span> | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*0.10%\**</span> | <span title="unvalidated">*98.57%\**</span> |
| [rkyv 0.8.10][rkyv] | <span title="unvalidated">*100.00%\**</span> <span title="validated upfront with error">*0.00%\**</span> | <span title="unvalidated">*97.88%\**</span> <span title="validated upfront with error">*0.09%\**</span> | <span title="unvalidated">*100.00%\**</span> |

[bilrost]: https://crates.io/crates/bilrost/0.1013.0
[bincode]: https://crates.io/crates/bincode/2.0.1
[bincode1]: https://crates.io/crates/bincode/1.3.3
[bitcode]: https://crates.io/crates/bitcode/0.6.6
[borsh]: https://crates.io/crates/borsh/1.5.7
[capnp]: https://crates.io/crates/capnp/0.21.1
[cbor4ii]: https://crates.io/crates/cbor4ii/1.0.0
[ciborium]: https://crates.io/crates/ciborium/0.2.2
[databuf]: https://crates.io/crates/databuf/0.5.0
[dlhn]: https://crates.io/crates/dlhn/0.1.7
[flatbuffers]: https://crates.io/crates/flatbuffers/25.2.10
[flexbuffers]: https://crates.io/crates/flexbuffers/25.2.10
[minicbor]: https://crates.io/crates/minicbor/1.0.0
[msgpacker]: https://crates.io/crates/msgpacker/0.4.8
[nachricht-serde]: https://crates.io/crates/nachricht-serde/0.4.0
[nanoserde]: https://crates.io/crates/nanoserde/0.2.1
[nibblecode]: https://crates.io/crates/nibblecode/0.1.0
[parity-scale-codec]: https://crates.io/crates/parity-scale-codec/3.7.5
[postcard]: https://crates.io/crates/postcard/1.1.1
[pot]: https://crates.io/crates/pot/3.0.1
[prost]: https://crates.io/crates/prost/0.13.5
[protobuf]: https://crates.io/crates/protobuf/3.7.2
[rkyv]: https://crates.io/crates/rkyv/0.8.10
[rmp-serde]: https://crates.io/crates/rmp-serde/1.3.0
[ron]: https://crates.io/crates/ron/0.10.1
[savefile]: https://crates.io/crates/savefile/0.18.6
[serde-brief]: https://crates.io/crates/serde-brief/0.1.1
[serde_bare]: https://crates.io/crates/serde_bare/0.5.0
[serde_cbor]: https://crates.io/crates/serde_cbor/0.11.2
[serde_json]: https://crates.io/crates/serde_json/1.0.140
[simd-json]: https://crates.io/crates/simd-json/0.15.1
[speedy]: https://crates.io/crates/speedy/0.8.7
[wincode]: https://crates.io/crates/wincode/0.1.0
[wiring]: https://crates.io/crates/wiring/0.2.4


## Footnotes:

\* *mouse over for situational details*

† *this deserialization capability is not supported*

‡ *buffer mutation is not supported (`capnp` and `flatbuffers` may but not for rust)*
