import Fastify from 'fastify';
import pg from 'pg';

const COLUMNS = `id::float8 AS id, name, email,
  to_char(created_at, 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"') AS created_at,
  to_char(updated_at, 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"') AS updated_at`;

const EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
const ID_RE = /^\d{1,18}$/;

function validate(body) {
  if (body === null || typeof body !== 'object' || Array.isArray(body)) {
    return 'O corpo deve ser um objeto JSON.';
  }
  const { name, email } = body;
  if (name === undefined || name === null || name === '') return 'O campo name é obrigatório.';
  if (typeof name !== 'string') return 'O campo name deve ser uma string.';
  if (name.length > 255) return 'O campo name deve ter no máximo 255 caracteres.';
  if (email === undefined || email === null || email === '') return 'O campo email é obrigatório.';
  if (typeof email !== 'string') return 'O campo email deve ser uma string.';
  if (email.length > 255) return 'O campo email deve ter no máximo 255 caracteres.';
  if (!EMAIL_RE.test(email)) return 'O campo email deve ser um e-mail válido.';
  return null;
}

export async function start(workers) {
  const total = Number(process.env.DB_MAX_CONNECTIONS) || 40;
  const pool = new pg.Pool({
    connectionString: process.env.DATABASE_URL,
    max: Math.max(1, Math.floor(total / workers)),
  });
  pool.on('error', () => {});

  const app = Fastify({ logger: false });

  app.setErrorHandler((err, _req, reply) => {
    const status = err.statusCode && err.statusCode >= 400 && err.statusCode < 500 ? err.statusCode : 500;
    if (status === 500) return reply.code(500).send({ message: 'Erro interno.' });
    return reply.code(status).send({ message: err.message });
  });

  app.get('/api/members', async () => {
    const { rows } = await pool.query(`SELECT ${COLUMNS} FROM members ORDER BY members.id DESC LIMIT 50`);
    return rows;
  });

  app.get('/api/members/:id', async (req, reply) => {
    const { id } = req.params;
    if (!ID_RE.test(id)) return reply.code(404).send({ message: 'Não encontrado.' });
    const { rows } = await pool.query(`SELECT ${COLUMNS} FROM members WHERE id = $1`, [id]);
    if (rows.length === 0) return reply.code(404).send({ message: 'Não encontrado.' });
    return rows[0];
  });

  app.post('/api/members', async (req, reply) => {
    const erro = validate(req.body);
    if (erro) return reply.code(422).send({ message: erro });
    try {
      const { rows } = await pool.query(
        `INSERT INTO members (name, email) VALUES ($1, $2) RETURNING ${COLUMNS}`,
        [req.body.name, req.body.email],
      );
      return reply.code(201).send(rows[0]);
    } catch (e) {
      if (e.code === '23505') return reply.code(422).send({ message: 'E-mail já cadastrado.' });
      throw e;
    }
  });

  await app.listen({ host: '0.0.0.0', port: Number(process.env.PORT) || 8000 });
}
