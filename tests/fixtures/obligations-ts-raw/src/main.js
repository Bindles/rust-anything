const http = require("http");

const args = process.argv.slice(2);
const port = Number(args[0] || 8080);

http
  .createServer((req, res) => {
    res.end(req.url === "/ping" ? "pong" : "not found");
  })
  .listen(port);
