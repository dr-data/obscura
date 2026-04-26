const http = require('http');

const server = http.createServer((req, res) => {
  res.writeHead(200, { 'Content-Type': 'text/plain' });
  res.end('You reached the secret internal server!\n');
});

server.listen(9090, '127.0.0.1', () => {
  console.log('Secret internal server running at http://127.0.0.1:9090/');
});
