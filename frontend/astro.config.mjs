// @ts-check
import { defineConfig } from 'astro/config';

import tailwindcss from '@tailwindcss/vite';
import node from '@astrojs/node';

// https://astro.build/config
export default defineConfig({
  site: process.env.SITE_URL || 'http://localhost:4321',
  output: 'server',
  devToolbar: { enabled: false },
  vite: {
    plugins: [tailwindcss()],
    server: {
      proxy: {
        '/graphql': {
          target: 'http://localhost:3000',
          changeOrigin: true,
          configure: (proxy) => {
            const secret = process.env.GRAPHQL_SECRET || '';
            if (secret) {
              proxy.on('proxyReq', (proxyReq) => {
                proxyReq.setHeader('x-api-key', secret);
              });
            }
          },
        },
        '/api': 'http://localhost:3000',
        '/uploads': 'http://localhost:3000',
        '/graphiql': 'http://localhost:3000',
      },
    },
  },
  adapter: node({ mode: 'standalone' }),
});
