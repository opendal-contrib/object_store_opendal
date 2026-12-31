# object_store_opendal

[![CI](https://github.com/opendal-contrib/object_store_opendal/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/object_store_opendal/actions/workflows/ci.yml)
[![Latest Version](https://img.shields.io/crates/v/object_store_opendal.svg)](https://crates.io/crates/object_store_opendal)
[![Documentation](https://docs.rs/object_store_opendal/badge.svg)](https://docs.rs/object_store_opendal)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)

`object_store_opendal` is an [`object_store`](https://crates.io/crates/object_store) implementation using [Apache OpenDAL™](https://opendal.apache.org/) (community-supported).

> **Note:** `object_store_opendal` originated in the Apache OpenDAL repository and is now independently developed and released by the opendal-contrib community outside the Apache Software Foundation (ASF). It is community-maintained outside the ASF and is not an ASF release. The Apache OpenDAL PMC does not maintain, audit, endorse, provide user support, or handle security/CVE reports for this project. Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software Foundation.

This crate lets you use the storage services supported by OpenDAL through the same `object_store` API.

## Compatibility

Each row lists a published `object_store_opendal` version with its compatible dependency lines and MSRV:

| `object_store_opendal` | `opendal` | `object_store` | MSRV |
| --- | --- | --- | --- |
| 0.61.0 | 0.60 | 0.14.2+ | 1.95 |
| 0.60.x | 0.59 | 0.14.1+ | 1.91 |
| 0.59.0 | 0.58.2 | 0.14.1+ | 1.91 |
| 0.58.0 | 0.58 | 0.13.1+ | 1.91 |

The `opendal` and `object_store` types must match the versions used elsewhere in the dependency graph. See [upgrade.md](upgrade.md) for migration notes.

## Useful Links

- Repository: https://github.com/opendal-contrib/object_store_opendal
- Documentation: https://docs.rs/object_store_opendal/
- Crates.io: https://crates.io/crates/object_store_opendal

## Examples

`object_store_opendal` 0.61 depends on the released [`opendal`](https://crates.io/crates/opendal) 0.60 crate. In OpenDAL 0.60, services are provided by split service crates and re-exported by the `opendal` facade when the matching `services-*` feature is enabled (for example, `services-s3` provides `opendal::services::S3`). Applications that construct an `opendal::Operator` should depend on `opendal` 0.60 so both crates share the same `Operator` type.

### 1. using `object_store` API to access S3

Add the following dependencies to your `Cargo.toml`:

```toml
[dependencies]
bytes = "1"
object_store = "0.14.2"
object_store_opendal = "0.61"
opendal = { version = "0.60", features = ["services-s3"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Build `OpendalStore` via `opendal::Operator`:

```rust
use std::sync::Arc;

use bytes::Bytes;
use object_store::path::Path;
use object_store::{ObjectStore, ObjectStoreExt, PutMode};
use object_store_opendal::OpendalStore;
use opendal::Operator;
use opendal::services::S3;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bucket = std::env::var("EXAMPLE_BUCKET")
        .expect("set EXAMPLE_BUCKET to an existing bucket you control");
    let region = std::env::var("EXAMPLE_REGION")
        .expect("set EXAMPLE_REGION to the bucket's region");

    // Credentials are loaded from the standard AWS environment or profile chain.
    let builder = S3::default()
        .bucket(&bucket)
        .region(&region);

    // Create a new operator
    let operator = Operator::new(builder)?;

    // Create a new object store
    let object_store = Arc::new(OpendalStore::new(operator));

    let path = Path::from("data/nested/test.txt");
    let bytes = Bytes::from_static(b"hello, world! I am nested.");

    // Fail instead of overwriting an existing object, and stop before reading.
    object_store
        .put_opts(&path, bytes.clone().into(), PutMode::Create.into())
        .await?;

    let content = object_store
        .get(&path)
        .await?
        .bytes()
        .await?;

    assert_eq!(content, bytes);
    Ok(())
}
```

Set `EXAMPLE_BUCKET` to an existing bucket you control and
`EXAMPLE_REGION` to that bucket's region. Credentials are loaded from the
standard AWS environment or profile chain, and the example uses the default
AWS S3 endpoint.

The example creates `data/nested/test.txt` with `PutMode::Create`, which
succeeds only when the object does not already exist. If the object already
exists, the write returns an error and the example exits before reading, so
existing data is neither overwritten nor deleted. The example also does not
clean up the object it creates.

### Build the operator from a URI

The `opendal` 0.60 facade registers the services enabled by its `services-*`
features in the process-wide `OperatorRegistry` when the default
`auto-register-services` feature is enabled. With the dependencies above
(`services-s3`), the S3 operator can also be created through the registered
`s3` scheme:

```rust
use object_store_opendal::OpendalStore;
use opendal::Operator;

let bucket = std::env::var("EXAMPLE_BUCKET")
    .expect("set EXAMPLE_BUCKET to an existing bucket you control");
let region = std::env::var("EXAMPLE_REGION")
    .expect("set EXAMPLE_REGION to the bucket's region");

let operator = Operator::from_uri(format!("s3://{bucket}/prefix?region={region}"))?;
let object_store = OpendalStore::new(operator);
```

If `auto-register-services` is disabled, enable `http-transport-reqwest` (and
`executors-tokio` for Tokio applications) alongside `services-s3`, then call
`opendal::install_default()` before loading a URI. This installs the enabled
process-wide HTTP transport and executor defaults and initializes the enabled
services. The explicit `S3` registration below is optional and still replaces
the registered builder:

```toml
opendal = { version = "0.60", default-features = false, features = [
    "executors-tokio",
    "http-transport-reqwest",
    "reqsign-rustcrypto",
    "services-s3",
] }
```

```rust
use opendal::services::S3;
use opendal::{Operator, OperatorRegistry};

opendal::install_default();
OperatorRegistry::get().register::<S3>("s3");
let operator = Operator::from_uri("s3://example-bucket/prefix?region=us-east-1")?;
```

`object_store_opendal` does not register an OpenDAL URI scheme.
`ObjectStoreBuilder` wraps an existing `object_store` value and is built
directly with `Operator::new(ObjectStoreBuilder::new(store))`; it cannot be
constructed from a URI.

### Path resolution

`OpendalStore` forwards every `object_store::path::Path` to the `Operator`,
which resolves it against the operator's configured `root`: a store path
`data/test.txt` reaches the service as `<root>/data/test.txt`. The store never
strips a leading prefix, because any prefix can be a legitimate object key
inside the root.

When the store is registered with a URL-based registry such as DataFusion's
`ObjectStoreRegistry`, the registry key contains only the registered URL's
scheme and authority, so the store receives the full path of each queried URL.
Keep the prefix in exactly one place to avoid the double-prefixing reported in
[apache/opendal#7786](https://github.com/apache/opendal/issues/7786):

- Leave the operator `root` unset so queried URLs carry the full path to each
  object, as `s3://bucket/key` does.
- Set `root` to the shared prefix and register the store under a URL whose
  queried paths are relative to it. For services such as `hf://` whose
  authority does not encode the bucket or repository, configure the repository
  on the builder and register a dedicated authority (for example
  `hf://myrepo`) so that `hf://myrepo/file` hands the store a
  repository-relative `file`.

### Object attributes and renames

`get` and `get_opts` expose the content attributes and user metadata returned
by the service in `GetResult.attributes`. To retrieve attributes without reading
the body, use `get_opts` with `GetOptions::with_head(true)`. The `head`
convenience method returns only `ObjectMeta`.

`rename` and `rename_if_not_exists` use OpenDAL's rename support when the
operator advertises the requested mode. Otherwise, the integration copies the
object and deletes the source after a successful copy. For distinct paths
(`from != to`), `rename_if_not_exists` requires conditional rename or
conditional copy, and `copy_if_not_exists` requires conditional copy, returning
`NotSupported` when the operator lacks those capabilities. A same-path overwrite
of an existing file succeeds and preserves its contents.

### Listing with an offset

`list_with_offset` returns objects whose encoded `object_store::path::Path`
compares greater than the offset. `OpendalStore` streams the requested prefix
from the backend and applies this comparison locally. With no prefix, the
backend listing starts at the operator root.

### Tune vectored reads

`OpendalStore` coalesces ranges separated by up to 1 MiB by default, matching
`object_store::OBJECT_STORE_COALESCE_DEFAULT`. Workloads that need to limit
over-fetching can configure the gap when constructing the store. `get_ranges`
applies it to each `Reader::fetch` call, including retries with ranges clipped
to the file size.

```rust
let object_store = OpendalStore::new(operator).with_get_ranges_gap(0);
```

A gap of `0` disables merging ranges separated by bytes. Overlapping or adjacent
ranges are still merged without over-fetching. Set an intermediate value to trade
fewer backend requests for additional bytes read. A gap of `0` can be useful for
HDFS scans that are sensitive to retaining large coalesced backing buffers.

### Tune multipart uploads

Set the buffered chunk size in bytes and the concurrency per multipart upload
when constructing the store:

```rust
let object_store = OpendalStore::new(operator)
    .with_multipart_chunk_size(16 * 1024 * 1024)
    .with_multipart_concurrency(4);
```

Both settings apply to multipart uploads, including `put_multipart` and
`put_multipart_opts`. They do not affect `put` or `put_opts`. Without an explicit
chunk size, OpenDAL continues to choose it from the service's capabilities. OpenDAL clamps an explicit size to the service's minimum and
maximum multipart sizes, and the final chunk may be smaller. The size must be
nonzero; passing zero panics.

Larger chunks reduce backend requests per byte uploaded, at the cost of more
buffered memory and more data to retransmit after a failed request.

Upload concurrency defaults to 8. Set it to 1 for sequential writes. Higher
concurrency can improve throughput at the cost of more buffered memory. Services
that do not support concurrent writes continue to write sequentially. Concurrency
must be nonzero; passing zero panics. This setting does not affect ordinary puts
or reads.

## Limitations and Backend-Specific Behavior

`OpendalStore` implements [`object_store::ObjectStore`] by delegating to an
`opendal::Operator`. Because OpenDAL targets many storage backends with
different native capabilities, some behaviors differ from native `object_store`
implementations (such as `InMemory`, `LocalFileSystem`, `AmazonS3`,
`GoogleCloudStorage`, or `MicrosoftAzure`):

- **Capability-dependent operations**: Optional operations depend on the
  underlying operator's capabilities (inspectable via
  `OpendalStore::info().capability()`) and return
  `object_store::Error::NotSupported` when unavailable:
  - `put_opts` with `PutMode::Create` requires `write_with_if_not_exists`.
  - `put_opts` with `PutMode::Update` requires at least one of `e_tag`
    (`write_with_if_match`) or `version` (`write_with_if_version_match`);
    supplying neither always returns `NotSupported`.
  - `copy` requires `copy`, and `copy_if_not_exists` requires
    `copy_with_if_not_exists`.
  - `rename` uses native `rename` when advertised, or falls back to
    `copy` followed by `delete`. The fallback is not atomic: if `delete` fails
    after `copy` succeeds, both source and destination remain.
  - `rename_if_not_exists` uses native `rename_with_if_not_exists` when
    advertised (for example, `fs` on Linux) or falls back to
    `copy_if_not_exists` followed by `delete`. That fallback only guards target
    creation and is not atomic with deleting the source; when neither
    capability is advertised, `rename_if_not_exists` returns `NotSupported`.
  - `get_opts` with `GetOptions::version` requires `read_with_version` for
    body reads, and `stat_with_version` for `GetOptions::head` or `stat`
    fallback paths (such as over-EOF ranges or local precondition evaluation).
- **Write atomicity and multipart uploads**:
  - Whether `put_opts`, `put_multipart_opts`, and `MultipartUpload::abort` are
    atomic depends on the underlying OpenDAL service. For example, OpenDAL's
    `fs` service writes directly to the target path by default and returns
    `NotSupported` from `abort()` unless configured with `atomic_write_dir`,
    whereas native `LocalFileSystem` always stages writes through temporary
    files.
  - `OpendalStore`'s `MultipartUpload` writes parts sequentially in call order
    through OpenDAL's `Writer` (which handles chunking and concurrent flushes
    internally). A failed, dropped, or cancelled `put_part` future poisons the
    upload so subsequent `put_part` and `complete` calls fail with
    `Error::Generic`; call `abort()` to clean up where supported. Await all
    `put_part` futures before calling `complete()`.
- **Metadata, attributes, tags, and extensions**:
  - `ObjectMeta::e_tag`, `ObjectMeta::version`, `PutResult::e_tag`, and
    `PutResult::version` are populated only when the backend returns them
    (`None` on backends such as `memory` and `fs`). When a backend omits
    `last_modified`, `ObjectMeta::last_modified` defaults to the Unix epoch
    (`1970-01-01T00:00:00Z`).
  - `OpendalStore` maps `CacheControl`, `ContentDisposition`,
    `ContentEncoding`, `ContentLanguage`, `ContentType`, and
    `Attribute::Metadata` on writes and reads. `Attribute::StorageClass` (and
    any future unknown `Attribute` variants) is ignored on writes and never
    returned on reads. Presentation headers such as `ContentType` are
    best-effort. `Attribute::Metadata` requires write user metadata support.
    A write requesting it returns `NotSupported` when the backend lacks that
    capability.
  - `PutOptions::tags`, `PutMultipartOptions::tags`, and request `extensions`
    are ignored, and response `extensions` are always empty.
- **Conditional reads and payloads**:
  - When a service cannot satisfy `get_opts` preconditions or metadata directly
    on read open, `OpendalStore` falls back to `stat` plus local
    `GetOptions::check_preconditions` evaluation before opening the reader. On
    backends without native read preconditions, this two-step check is not
    atomic with reading the body, and `if_match` fails with
    `Error::Precondition` when the backend does not populate `e_tag`.
  - `OpendalStore` always returns `GetResultPayload::Stream`, never
    `GetResultPayload::File`.
- **Paths**:
  - `OpendalStore` percent-decodes an `object_store::path::Path` before passing
    it to OpenDAL. A path part that contains `/` (encoded as `%2F`) cannot be
    represented, because OpenDAL treats `/` as its separator. Operations on such
    paths return `Error::NotSupported` instead of addressing another object.
- **Deletes**:
  - OpenDAL's `delete` is idempotent: deleting a missing object succeeds rather
    than returning `Error::NotFound` (unlike native `LocalFileSystem`).
  - `delete_stream` deletes locations one by one sequentially through
    `Operator::delete` instead of using bulk-delete APIs or concurrent batches.
- **Listing**:
  - `list_with_offset` does not push `offset` down to backend cursors; it lists
    the requested prefix recursively and filters locally by encoded
    `object_store::path::Path` order, scanning entries before `offset`.
  - When a backend omits `last_modified` in list responses, `list` uses the
    Unix epoch. `list_with_offset` and `list_with_delimiter` issue an additional
    `stat` call for each returned object whose timestamp is missing. If that
    follow-up `stat` returns `NotFound`, the entry is omitted, so a successful
    listing can temporarily omit objects because of replica lag or concurrent
    deletion. Other `stat` errors are returned, and plain `list` does not issue
    the extra `stat` call.
  - Listing order follows the underlying backend and is not guaranteed to be
    sorted.
- **Optional `object_store` traits, error mapping, and `new_amazon_s3`**:
  - `OpendalStore` does not implement the optional `MultipartStore`, `Signer`,
    or `PaginatedListStore` traits from `object_store`.
  - OpenDAL maps `NotFound`, `Unsupported`, `AlreadyExists`,
    `ConditionNotMatch`, and `PermissionDenied` to dedicated `object_store::Error`
    variants; all other OpenDAL `ErrorKind` values map to `Error::Generic`.
    The exception is opening a read: `head`, `get`, and `get_opts` map both
    `IsADirectory` and `NotADirectory` to `Error::NotFound`.
  - `OpendalStore::new_amazon_s3` (with feature `services-s3`) translates only
    `Endpoint`, `Region`, `Bucket`, `AccessKeyId`, `SecretAccessKey`, `Token`,
    `VirtualHostedStyleRequest`, and `SkipSignature` from `AmazonS3Builder`;
    other S3 builder options are not forwarded.

[`object_store::ObjectStore`]: https://docs.rs/object_store/latest/object_store/trait.ObjectStore.html

## WASM support

To build with `wasm32-unknown-unknown` target, you need to enable the `send_wrapper` feature:

```sh
cargo build --target wasm32-unknown-unknown --features send_wrapper
```

## Development and Testing

Run the standalone checks locally:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --lib --no-deps --all-features
```

The behavior tests in `tests/behavior` use the OpenDAL testkit environment variables. The filesystem job sets `OPENDAL_TEST=fs` and `OPENDAL_FS_ROOT`; the S3 job runs against a job-local S3-compatible fixture with `OPENDAL_TEST=s3` and the `OPENDAL_S3_*` variables. See [`.github/workflows/ci.yml`](.github/workflows/ci.yml) for the exact configuration.

## License and Trademarks

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

Apache OpenDAL, OpenDAL, and Apache are either registered trademarks or trademarks of the Apache Software Foundation.
