# Changelog

## Unreleased

### Added

- Forward `content_encoding` and `content_language` attributes on writes through `ObjectStoreService`.

### Fixed

- Buffer small `ObjectStoreService` multipart writes to the 5 MiB minimum part size so stores that enforce a minimum accept the upload; stores with different limits can override the capability.
- Return `object_store::Error::NotFound` from `head`, `get`, and `get_opts` for paths below a regular file, including OpenDAL's `NotADirectory` error.
- Omit entries whose follow-up `stat` returns `NotFound` in `list_with_offset` and `list_with_delimiter` instead of failing the listing; other `stat` errors still propagate.

### Documentation

- Add published-version compatibility notes, standalone community-maintenance and attribution information, and verified `opendal` 0.60 URI and S3 usage examples.
