set shell := ["sh", "-eu", "-c"]

fmt:
    scripts/check_format.sh

test:
    scripts/check_tests.sh

clippy:
    scripts/check_clippy.sh

rust-conventions:
    scripts/check_rust_file_conventions.sh

markdown:
    scripts/check_markdown_conventions.sh

workflows:
    scripts/check_workflows.sh

quality: fmt rust-conventions markdown workflows test clippy
