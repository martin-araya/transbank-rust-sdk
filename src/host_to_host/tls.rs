//! Configuración y transporte servidor **Two-Way TLS (mTLS 1.2+)** habilitado con la feature `host-to-host-tls`.
//!
//! Permite a la Caja autenticar al Pinpad WiFi validando su certificado cliente contra `CAClient.PEM`
//! y presentando `server.PEM` + `server.key` sobre `rustls` (ring provider).

use super::error::H2hError;
use super::protocol::H2hTransport;
use rustls::server::WebPkiClientVerifier;
use rustls::{RootCertStore, ServerConfig, ServerConnection, StreamOwned};
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, PrivateKeyDer};
use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream, ToSocketAddrs};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

/// Two-Way TLS (mTLS) server configuration for the POS register ("Caja") accepting Pinpad connections.
#[derive(Debug, Clone)]
pub struct H2hTlsConfig {
    server_config: Arc<ServerConfig>,
}

impl H2hTlsConfig {
    /// Builds a Two-Way TLS 1.2+ configuration from PEM byte slices:
    /// - `server_cert_pem`: `server.PEM` (certificate chain presented by the register)
    /// - `server_key_pem`: `server.key` (private key for the register)
    /// - `ca_client_pem`: `CAClient.PEM` (CA certificates trusted to verify the Pinpad client cert)
    pub fn from_pem_bytes(
        server_cert_pem: &[u8],
        server_key_pem: &[u8],
        ca_client_pem: &[u8],
    ) -> Result<Self, H2hError> {
        let server_certs: Vec<CertificateDer<'static>> =
            CertificateDer::pem_slice_iter(server_cert_pem)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| H2hError::Tls(format!("Invalid server PEM certificate: {e}")))?;
        if server_certs.is_empty() {
            return Err(H2hError::Tls(
                "Server PEM contains no certificates".to_string(),
            ));
        }

        let server_key = PrivateKeyDer::from_pem_slice(server_key_pem)
            .map_err(|e| H2hError::Tls(format!("Invalid server private key PEM: {e}")))?;

        let ca_certs: Vec<CertificateDer<'static>> = CertificateDer::pem_slice_iter(ca_client_pem)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| H2hError::Tls(format!("Invalid client CA PEM certificate: {e}")))?;
        if ca_certs.is_empty() {
            return Err(H2hError::Tls(
                "Client CA PEM contains no certificates".to_string(),
            ));
        }

        let mut root_store = RootCertStore::empty();
        for cert in ca_certs {
            root_store
                .add(cert)
                .map_err(|e| H2hError::Tls(format!("Failed adding client CA cert: {e}")))?;
        }

        let client_verifier = WebPkiClientVerifier::builder(Arc::new(root_store))
            .build()
            .map_err(|e| H2hError::Tls(format!("Failed building client cert verifier: {e}")))?;

        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let server_config = ServerConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS12, &rustls::version::TLS13])
            .map_err(|e| H2hError::Tls(format!("TLS protocol setup failed: {e}")))?
            .with_client_cert_verifier(client_verifier)
            .with_single_cert(server_certs, server_key)
            .map_err(|e| H2hError::Tls(format!("TLS server cert/key setup failed: {e}")))?;

        Ok(Self {
            server_config: Arc::new(server_config),
        })
    }

    /// Loads Two-Way TLS credentials from `server.PEM`, `server.key`, and `CAClient.PEM` files.
    pub fn from_pem_files(
        server_cert_path: impl AsRef<Path>,
        server_key_path: impl AsRef<Path>,
        ca_client_path: impl AsRef<Path>,
    ) -> Result<Self, H2hError> {
        let cert_bytes = fs::read(server_cert_path)?;
        let key_bytes = fs::read(server_key_path)?;
        let ca_bytes = fs::read(ca_client_path)?;
        Self::from_pem_bytes(&cert_bytes, &key_bytes, &ca_bytes)
    }

    /// Returns the underlying `rustls::ServerConfig`.
    pub fn server_config(&self) -> &Arc<ServerConfig> {
        &self.server_config
    }

    /// Wraps an accepted [`TcpStream`] into a Two-Way TLS [`H2hTlsTransport`].
    pub fn accept_stream(&self, mut stream: TcpStream) -> Result<H2hTlsTransport, H2hError> {
        stream.set_nodelay(true)?;
        let mut conn = ServerConnection::new(Arc::clone(&self.server_config))
            .map_err(|e| H2hError::Tls(format!("TLS server connection failed: {e}")))?;
        conn.complete_io(&mut stream)
            .map_err(|e| H2hError::Tls(format!("TLS handshake I/O error: {e}")))?;
        Ok(H2hTlsTransport {
            inner: StreamOwned::new(conn, stream),
        })
    }
}

/// Mutual-TLS TCP server socket bound to a local address waiting for Pinpad connections.
#[derive(Debug)]
pub struct H2hTlsServer {
    listener: TcpListener,
    tls: H2hTlsConfig,
}

impl H2hTlsServer {
    pub fn bind(addr: impl ToSocketAddrs, tls: H2hTlsConfig) -> Result<Self, H2hError> {
        let listener = TcpListener::bind(addr)?;
        Ok(Self { listener, tls })
    }

    pub fn local_addr(&self) -> Result<std::net::SocketAddr, H2hError> {
        Ok(self.listener.local_addr()?)
    }

    pub fn accept(&self) -> Result<H2hTlsTransport, H2hError> {
        let (stream, _peer) = self.listener.accept()?;
        self.tls.accept_stream(stream)
    }
}

/// Host-to-Host transport encrypted with Two-Way TLS (`rustls`).
#[derive(Debug)]
pub struct H2hTlsTransport {
    inner: StreamOwned<ServerConnection, TcpStream>,
}

impl Read for H2hTlsTransport {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.inner.read(buf)
    }
}

impl Write for H2hTlsTransport {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.inner.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

impl H2hTransport for H2hTlsTransport {
    fn set_read_timeout(&mut self, timeout: Option<Duration>) -> Result<(), H2hError> {
        self.inner.get_mut().set_read_timeout(timeout)?;
        Ok(())
    }

    fn close(&mut self) -> Result<(), H2hError> {
        self.inner.conn.send_close_notify();
        let _ = self.inner.conn.complete_io(&mut self.inner.sock);
        self.inner.sock.shutdown(Shutdown::Both)?;
        Ok(())
    }
}
