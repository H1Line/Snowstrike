FROM debian:bookworm-slim
WORKDIR /app
COPY --chmod=755 SnowstrikeServer.x86_64 ./
COPY Godot-*.txt ./
ENV HOME=/tmp
USER 10001:10001
EXPOSE 28998/udp
ENTRYPOINT ["./SnowstrikeServer.x86_64", "--headless", "--", "--host-first-client", "--port", "28998"]
