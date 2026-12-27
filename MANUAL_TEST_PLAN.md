# Manual test plan

Record the Git commit, OS, CPU, Tabularis version and etcd image tag. Use
synthetic data. Leave a check pending if its prerequisite is unavailable.

## Scaffold

- [ ] Run `just lint`, `just test` and `just release` from a clean checkout.
- [ ] Run the README stdio example. Expect two JSON lines with the original
      IDs, a null initialization result and a connection error with code -32000.
- [ ] Run `./scripts/check-fixture.sh`. Confirm that all checks pass and the
      temporary Compose project is removed.
- [ ] Use `just dev-install` with a test profile. Restart Tabularis. Find etcd
      in the connection picker, check port 2379 and confirm there is no
      database selector or connection-string import. Test Connection should
      display the scaffold error. No live connection should be saved as healthy.
- [ ] Trigger Release manually and inspect the five ZIPs. Each root contains
      only the executable, `.tabularium` and `LICENSE`. Confirm no release
      was published by the manual run.

## After the client and query milestones

- [ ] Run `just fixture-up`. Verify Test Connection and ping on localhost.
      Stop the fixture and verify a bounded failure. Repeat with TLS and
      an invalid CA in a separate secured test environment.
- [ ] Compare an exact read of `/demo/app/name` with `Tabularis`. Read the
      `/demo/` prefix with page size one. Expect three keys, no duplicates
      and no `/demo-other/outside`. Verify the bytes of `/demo/binary`
      round-trip as `00 ff 01`.
- [ ] Confirm a restricted user cannot read outside its prefix. Try PUT,
      DELETE and a multi-command input. Check the original data with etcdctl.
- [ ] Cancel an in-flight read, run another read and restart the application.
      Check error output for credentials and value disclosure.
- [ ] Repeat through Tabularis web. Run `just fixture-down` after testing.
