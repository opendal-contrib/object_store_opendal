// Licensed to the Apache Software Foundation (ASF) under one
// or more contributor license agreements.  See the NOTICE file
// distributed with this work for additional information
// regarding copyright ownership.  The ASF licenses this file
// to you under the Apache License, Version 2.0 (the
// "License"); you may not use this file except in compliance
// with the License.  You may obtain a copy of the License at
//
//   http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing,
// software distributed under the License is distributed on an
// "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY
// KIND, either express or implied.  See the License for the
// specific language governing permissions and limitations
// under the License.

#[cfg(feature = "services-s3")]
use bytes::Bytes;
#[cfg(feature = "services-s3")]
use object_store::aws::AmazonS3Builder;
#[cfg(feature = "services-s3")]
use object_store::path::Path as ObjectStorePath;
#[cfg(feature = "services-s3")]
use object_store::{ObjectStore, ObjectStoreExt, PutMode};
#[cfg(feature = "services-s3")]
use object_store_opendal::OpendalStore;

#[cfg(feature = "services-s3")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bucket = std::env::var("EXAMPLE_BUCKET")
        .expect("set EXAMPLE_BUCKET to an existing bucket you control");
    let region =
        std::env::var("EXAMPLE_REGION").expect("set EXAMPLE_REGION to the bucket's region");

    // Credentials are loaded from the standard AWS environment or profile chain.
    let builder = AmazonS3Builder::from_env()
        .with_bucket_name(bucket)
        .with_region(region);
    let s3_store = OpendalStore::new_amazon_s3(builder)?;

    let path = ObjectStorePath::from("data/nested/test.txt");
    let bytes = Bytes::from_static(b"hello, world! I am nested.");

    // Fail instead of overwriting an existing object, and stop before reading.
    s3_store
        .put_opts(&path, bytes.clone().into(), PutMode::Create.into())
        .await?;

    let content = s3_store.get(&path).await?.bytes().await?;

    assert_eq!(content, bytes);
    Ok(())
}

#[cfg(not(feature = "services-s3"))]
fn main() {
    println!("The 'services-s3' feature is not enabled.");
}
