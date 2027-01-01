# Manual test plan

Record the Git commit, OS, CPU, Tabularis version and etcd image tag. Use
synthetic data. Leave a check pending if its prerequisite is unavailable.
See the [0.1.0 release verification report](reports/phase4/README.md) for the
latest desktop, Web and archive results.

## Scaffold

- [ ] Run `just lint`, `just test` and `just release` from a clean checkout.
- [ ] Run the README stdio example. Expect two JSON lines with the original
      IDs, a null initialization result and a connection error with code -32000
      when the fixture is stopped. Expect `{"success":true}` when running.
- [ ] Run `./scripts/check-fixture.sh`. Confirm that all checks pass and the
      temporary Compose project is removed.
- [ ] Use `just dev-install` with a test profile. Restart Tabularis. Find etcd
      in the connection picker, check port 2379 and confirm there is no
      database selector or connection-string import. Test Connection should
      reject implicit plaintext. Select Disabled for the anonymous local fixture.
- [ ] Verify the SSL tab exposes CA, client certificate and key paths. Use a
      secured fixture with Verify Identity, a trusted CA and a restricted user.
      Repeat with mTLS, a mismatched host and a wrong password. Confirm errors
      do not disclose server messages, credentials or certificate paths.
- [ ] Leave the initial SSL mode untouched. Confirm the driver attempts verified
      TLS and will not fall back to plaintext. After testing mTLS, switch the
      same form to Disabled with a loopback host and empty login. Hidden paths
      must not prevent the connection. Adding a password must still fail.
- [ ] In two Web tabs, start a check against a stalled listener, then immediately
      check a healthy server. Expect the healthy reply first and a timeout for
      the stalled check. Retry both with correct settings. Stock Web 0.38.0
      and 0.39.0 are known to fail the ordering check in the host; record it
      separately from plugin stdio concurrency.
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
