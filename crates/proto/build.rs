fn main() -> Result<(), Box<dyn std::error::Error>> {
    let protos = [
        "proto/nightbridge/common/v1/common.proto",
        "proto/nightbridge/daemon/v1/daemon.proto",
        "proto/nightbridge/peers/v1/peers.proto",
        "proto/nightbridge/transfers/v1/transfers.proto",
        "proto/nightbridge/inbox/v1/inbox.proto",
        "proto/nightbridge/events/v1/events.proto",
    ];

    for proto in protos {
        println!("cargo:rerun-if-changed={proto}");
    }

    tonic_build::configure()
        .build_client(true)
        .build_server(true)
        .compile_protos(&protos, &["proto"])?;

    Ok(())
}
