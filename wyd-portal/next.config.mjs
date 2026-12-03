/** @type {import('next').NextConfig} */
const nextConfig = {
  // A imagem do `wyd-ops` copia `.next/standalone`; sem isto o runtime precisaria do
  // `node_modules` inteiro.
  output: "standalone",
  // `pg` abre sockets e `@node-rs/argon2` é addon nativo: ambos ficam fora do bundle.
  serverExternalPackages: ["pg", "@node-rs/argon2"],
  async headers() {
    return [
      {
        source: "/conta",
        headers: [{ key: "cache-control", value: "private, no-store" }],
      },
    ];
  },
};

export default nextConfig;
