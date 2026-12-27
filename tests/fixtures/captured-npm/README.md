# Browser capture inputs

The reference tools use the current npm lockfiles. Older measurements used
different packages, so rehashing today's installation would misidentify the
code that produced those measurements. These files preserve the exact inputs
identified by the original SHA-256 values at b56c3df7. They are test data
with a .txt suffix. Neither npm nor the Rust library loads them as code.

- Manifest and lockfile paths are relative to reference/.
- The packages directory replaces node_modules in each original path.
- The scripts directory holds capture scripts whose imports have since moved.
- The package sources come from @base-ui/react 1.6.0, @base-ui/utils 0.3.1,
  input-otp 1.4.2 and sonner 2.0.7. Their registry archives were checked against
  lockfile integrity values and each file against its recorded capture hash.
  The package directories include the MIT notices. The input-otp notice comes
  from the [matching upstream revision](https://github.com/guilhermerodz/input-otp/blob/81ccdb48c010d800b24942aa231909f0c971b1ca/LICENSE).

Run `npm test` under reference/ to check the bytes and current import paths.
New captures use the active installation. Preserve the original inputs when
refreshing a dependency and only replace observations after a new capture.
