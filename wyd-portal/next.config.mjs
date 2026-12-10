/** @type {import('next').NextConfig} */
const nextConfig = {
  // A imagem do `wyd-ops` copia `.next/standalone`; sem isto o runtime precisaria do
  // `node_modules` inteiro.
  output: "standalone",
  // `pg` abre sockets e `@node-rs/argon2` é addon nativo: ambos ficam fora do bundle.
  serverExternalPackages: ["pg", "@node-rs/argon2"],
  // `forbidden()` é o 403 real da área administrativa; sem a flag o Next devolve 500.
  experimental: { authInterrupts: true },
  async headers() {
    return [
      {
        source: "/conta",
        headers: [{ key: "cache-control", value: "private, no-store" }],
      },
      // O perfil público não é diretório (`WYDPOR-F7.md` §Perfil não é diretório): o `robots.txt`
      // pede para não rastrear `/personagem/`, e este cabeçalho repete o pedido na resposta, para o
      // caso de o rastreador chegar por link direto.
      {
        source: "/personagem/:id*",
        headers: [{ key: "x-robots-tag", value: "noindex, nofollow" }],
      },
    ];
  },
};

export default nextConfig;
