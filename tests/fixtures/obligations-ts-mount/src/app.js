const express = require('express');
const { execSync } = require('child_process');
const users = require('./users');

const API_PREFIX = '/api/v1';
const app = express();
app.use(API_PREFIX, users);
app.use(['/admin', '/staff'], users);

execSync('pg_dump "$DATABASE_URL" > /tmp/dump.sql');

async function main() {
  const { env } = await import('node:process');
  app.listen(env.PORT);
}

main();
