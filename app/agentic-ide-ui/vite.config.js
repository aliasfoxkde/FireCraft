import { defineConfig } from 'vite';

export default defineConfig({
  base: './',
  build: {
    outDir: '../ide-dist',
    emptyOutDir: true,
    assetsDir: 'assets',
    rollupOptions: {
      input: { index: new URL('./index.html', import.meta.url).pathname },
      output: {
        entryFileNames: '[name].js',
        chunkFileNames: 'assets/[name]-[hash].js',
        assetFileNames: 'assets/[name]-[hash][extname]',
      },
    },
  },
});
