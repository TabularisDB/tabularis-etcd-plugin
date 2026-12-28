fn main() -> std::io::Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let result = runtime.block_on(etcd_plugin::serve());
    // Do not wait indefinitely for abandoned DNS or filesystem workers on EOF.
    runtime.shutdown_background();
    result
}
