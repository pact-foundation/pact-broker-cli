# Changelog

All notable changes to this project will be documented in this file.


## [1.0.1] _2026-12-02_

### 🐛 Bug Fixes

-   Read the dry-run environment variables in can-i-deploy and can-i-merge

### 📚 Documentation

-   Note v1.0.0 has no breaking changes


## [1.0.0] _2026-11-23_

> [!NOTE]
>
> Version 1.0.0 contains no breaking changes.
> The major version marks a commitment to stability, following the deprecation of the Ruby-based Pact CLI.

### 🚀 Features

-   _(pactflow)_ Name a provider contract on publish
-   _(pactflow)_ Delete a provider contract
-   _(pactflow)_ List the provider contracts of a provider version

### 🐛 Bug Fixes

-   Do not exchange token if contract url is public ([#247](https://github.com/pact-foundation/pact-broker-cli/issues/247))
-   Refuse a final path segment ending in .zip
-   Print a failed request once, with its notices
-   _(pactflow)_ Delete a contract whose version ends in a stripped suffix
-   _(pactflow)_ Refuse a list response without a contracts array

### 🧪 Testing

-   _(pactflow)_ Cover the old-server warning of a publish
-   _(pactflow)_ Parse --contract-name from argv
-   _(pactflow)_ Cover the delete-provider-contract command layer
-   _(pactflow)_ Cover the list-provider-contracts command layer


## [0.9.2] _2026-11-13_

### 🛠️ Miscellaneous Tasks

-   Run dist init


## [0.9.1] _2026-11-13_

### 🚀 Features

-   _(publish-provider-contract)_ Accept a swaggerhub hosted contract URL in publish-provider-co… ([#208](https://github.com/pact-foundation/pact-broker-cli/issues/208))

### 🐛 Bug Fixes

-   _(get-pacts)_ Resolve panic and download failure for single pact response
-   _(get-pacts)_ Save a single pact response without fetching it again

### 🚜 Refactor

-   _(get-pacts)_ Borrow the pacts view instead of cloning the response

### 🧪 Testing

-   _(get-pacts)_ Cover the latest consumer pact end to end

### 📦 Other

-   Notify homebrew-tap and scoop after a release

### 🛠️ Miscellaneous Tasks

-   Cargo fmt


## [0.9.0] _2026-10-09_

### 🚀 Features

-   Add BrokerPath for encoded URL paths

### 🐛 Bug Fixes

-   Validate values expanded into HAL templates
-   Encode branch and tag names in version URLs
-   Encode deployment and environment paths
-   Encode get-pacts, provider-states and webhooks
-   Report non-UTF-8 arguments without panicking
-   Keep query strings on broker hrefs
-   Read broker relation hrefs verbatim
-   Keep double-slash hrefs on the broker host
-   Keep pact downloads inside --download-dir

### 🚜 Refactor

-   Name invalid path values by their key
-   Resolve broker paths with Url::join

### 🧪 Testing

-   Cover webhook uuid and PactFlow provider paths
-   Cover path encoding for every command


## [0.8.8] _2026-09-16_

### 🐛 Bug Fixes

-   Create or update webhook logic #157


## [0.8.7] _2026-09-11_

### 🐛 Bug Fixes

-   Ensure custom headers are propogated in delete/patch/put/post

### 🧪 Testing

-   Update pact files post testing against pact_broker


## [0.8.6] _2026-07-13_

### 🐛 Bug Fixes

-   _(create-webhook)_ Fix issue with header parsing & payload

### 🛠️ Miscellaneous Tasks

-   New lint errors in latest version of rust/clippy


## [0.8.5] _2026-07-01_

### 🐛 Bug Fixes

-   _(record-deployment)_ Set target to application_instance if set
-   _(record-undeployment)_ Support application-instance when undeploying apps

### 🛠️ Miscellaneous Tasks

-   _(ci)_ Wire legacy-artifacts into the release pipeline


## [0.8.4] _2026-06-29_

### 🐛 Bug Fixes

-   _(can-i-deploy)_ Ensure ignore argument is passed to matrix query


## [0.8.3] _2026-06-26_

### 🛠️ Miscellaneous Tasks

-   _(ci)_ Fix container job permissions


## [0.8.2] _2026-06-26_

### 🚀 Features

-   _(ci)_ Wire in container publishing

### 🐛 Bug Fixes

-   _(can-i-deploy)_ Use latestby=cvpv when targeting an environment ([#102](https://github.com/pact-foundation/pact-broker-cli/issues/102))


## [0.8.1] _2026-06-16_

### 🚀 Features

-   Switch to cargo-dist for installer scripts

### 📚 Documentation

-   Update readme for new installation

### 🛠️ Miscellaneous Tasks

-   _(ci)_ Drop aarch64-pc-windows-msvc target pending ring fix


## [0.8.0] _2026-06-16_

### 🎨 Styling

-   Format
-   Format

### 🧪 Testing

-   Run publish provider contract tests on all platforms

### 🛠️ Miscellaneous Tasks

-   Bootstrap cargo-dist for multi-platform binary builds
-   _(lint)_ Address clippy pattern warnings
-   _(lint)_ Fix never-looping for loop in record_support_ended
-   _(lint)_ Apply auto-fixable clippy suggestions
-   _(lint)_ Eliminate dead code warnings from binary by exporting build_cli via lib
-   _(lint)_ Remove unused imports and prefix unused variables with _
-   _(lint)_ Resolve all remaining clippy warnings
-   _(lint)_ Remove unused variables and parameters rather than suppressing with _
-   _(ci)_ Tweak dist install location and alias

## [0.5.0] - 2025-10-30

### Features

- Add provider-states list command
- Describe-versions environment support
- Delete-version-tag
- Delete-webhook
- Get-pacts by provider by branch command
- Addd custom-header arg and pass to HalClient

### Miscellaneous Tasks

- Use HalClient is delete-webhook
- Fmt
- Relax response expectation

### Testing

- Update pact tests with new endpoints

## [0.4.1] - 2025-10-24

### Bug Fixes

- Process broker notices and print on error - 409 conflict but cover all error cases
- Error on pact merge duplicate interactions - interaction/state

## [0.4.0] - 2025-10-23

### Bug Fixes

- Pretty format pact source errors, and ensure error msg printed

### Features

- Merge pact files with same consumer/provider before publishing

## [0.3.0] - 2025-10-22

### Features

- Add otel configuration

## [0.2.2] - 2025-10-18

### Bug Fixes

- Add ssl args to pactflow client
- Return ExitCode throughout rather than using process exit
- Ensure publish pacts errors if no files found

### Miscellaneous Tasks

- Output pact validation output in json
- Some refactoring of error message processing

## [0.2.1] - 2025-10-17

### Bug Fixes

- Compat layer --verbose flag mapped to log-level info. can-i-deploy latest support opt tag

### Miscellaneous Tasks

- Ensure Cargo.lock is updated with new version number pre release

## [0.2.0] - 2025-10-14

### Features

- Align with og pact_broker-client - unamed arg for pact-broker-publish

### Miscellaneous Tasks

- Record-deployment, not release
- Update cargo lockfile [ci skip]
- Update install script to retain exe suffix

## [0.1.0] - 2025-10-09

### Bug Fixes

- Update git branch/commit commands to match ruby env var matches
- Add branch command to can-i-deploy

### Features

- Remove `pact-broker` from top level argument

### Miscellaneous Tasks

- Cargo manifest detail / include file list
- Reduce keywords, cargo max 5
- Rename the repo owner to pact-foundation
- Use PACTFLOW_PACT_OSS_TOKEN
- Restrict can-i-deploy to Pact Broker - master branch
- Pass through broker url as var
- Dont use pull request head sha in can-i-deploy/record-release
- Point to feat/pact-broker-cli-rewrite-rust branch on pact_broker side
- Enable all targets again
- Only record release on tagged release
- Fix up test and readme cmds post rename

### Ci

- Toolchain stable for publish wf
- Cargo publish no confirm
- Add can-i-deploy/record-release
- Publish/c-i-d/record-deployment

## [0.0.1] - 2025-09-28

### Features

- Initial release

<!-- generated by git-cliff -->## [latest] - 2026-02-10

### Bug Fixes

- In POSIX sh, [[ ]] is undefined
- Sh does not have pipefail option

### Features

- Make sure to fail even on pipe
- Allow to pass version as argument to action
- Use own action for cli install during test and fix security variables injection
- Use GitHub Tools Cache to store binary
- Support file path for --verification-results flag ([#21](https://github.com/orhun/git-cliff/issues/21))

### Miscellaneous Tasks

- Ensure changelog doesnt get clobbered [ci-skip]
- Update badge [ci skip]
- Opt into safe/basic parsing for install script [skip ci]

<!-- generated by git-cliff -->
## [0.6.1] - 2026-02-23

### Bug Fixes

- Fix issue with create-or-update-webhook returning 404 and not respecting uuid

### Miscellaneous Tasks

- Match provider states and test pact broker master branch
- Match content type on 404

<!-- generated by git-cliff -->
## [latest] - 2026-03-02

### Bug Fixes

- Ensure verification results are printed

### Miscellaneous Tasks

- Cargo fmt

<!-- generated by git-cliff -->
## [latest] - 2026-03-12

### Bug Fixes

- Update all deps bar reqwest to 0.13.x
- Take context paths into account when fetching the root HAL resource

<!-- generated by git-cliff -->
## [latest] - 2026-05-05

### Bug Fixes

- Pin softprops to v2.5.0

### Features

- Add VERIFICATION TYPE column and align with API changes ([#32](https://github.com/orhun/git-cliff/issues/32))

<!-- generated by git-cliff -->
## [0.7.1] - 2026-06-01

### Miscellaneous Tasks

- Update rust crate uuid to v1.23.2

<!-- generated by git-cliff -->
