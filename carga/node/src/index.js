import cluster from 'node:cluster';

const WORKERS = 4;

if (cluster.isPrimary) {
  for (let i = 0; i < WORKERS; i++) cluster.fork();
  cluster.on('exit', () => {
    // um worker caiu: sobe outro para manter os 4 núcleos ocupados
    cluster.fork();
  });
} else {
  const { start } = await import('./server.js');
  await start(WORKERS);
}
