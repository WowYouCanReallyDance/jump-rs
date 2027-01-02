# syntax=docker/dockerfile:1
#
# 静态 musl 二进制镜像（scratch，无 shell、无 libc）。
# 构建上下文需包含从 Release 归档解压出的两个二进制：
#   jump-rs-linux-amd64 / jump-rs-linux-arm64
FROM scratch
ARG TARGETARCH
COPY jump-rs-linux-${TARGETARCH} /jump-rs
ENTRYPOINT ["/jump-rs"]
