IMAGE ?= ebpf-hello-rs

.PHONY: build run clean

build:
	docker build -t $(IMAGE) .

# Needs --privileged (BPF + debugfs). Linux kernel only; Docker Desktop's VM works.
run: build
	docker run --rm --privileged --pid=host $(IMAGE)

clean:
	-docker rmi $(IMAGE)
