
alias t := test

build version="":
  cargo build --{{version}}

test:
  cargocargo nextest

lint:
  echo Linting…