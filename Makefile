rust-version:
	@echo "Rust command-line utility versions:"
	rustc --version 			#rust compiler
	cargo --version 			#rust package manager
	rustfmt --version			#rust code formatter
	rustup --version			#rust toolchain manager
	clippy-driver --version		#rust linter

format:
	cargo fmt --quiet

install:
	# Install if needed
	#@echo "Updating rust toolchain"
	#rustup update stable
	#rustup default stable 

lint:
	cargo clippy --quiet

test:
	cargo test --quiet

watch:
	cargo lambda watch

build1: 
	cargo lambda build --bin main --release 

build2: 
	cargo lambda build --bin db --release 

build3: 
	cargo lambda build --bin retrieve --release 

deploy1:
	cargo lambda deploy --binary-name main

deploy2:
	cargo lambda deploy --binary-name db

deploy3:
	cargo lambda deploy --binary-name retrieve

# only did one but ideally do all 3
aws-invoke: 
	cargo lambda invoke --remote main --data-ascii "{ "number": 10}" 

# only did one but ideally do all 3
invoke:
	cargo lambda invoke --data-ascii "{ "number": 10}" 

all: format lint test 