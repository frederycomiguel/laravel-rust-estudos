"""Teste de contrato da API de membros. Vale para todas as versões (PHP, Go, Rust, axum, Node, Go puro).

Uso, de dentro de carga/:
    docker run --rm --network <rede> -v "$PWD/contrato:/t:ro" python:3.13-alpine python /t/test_contrato.py http://<app>:8000

Só biblioteca padrão. Sai com código 1 se algum caso falhar.
"""

import json
import sys
import time
import urllib.error
import urllib.request

BASE = sys.argv[1].rstrip("/") if len(sys.argv) > 1 else "http://localhost:8000"
falhas = []


def req(method, path, body=None, raw=None):
    data = raw if raw is not None else (json.dumps(body).encode() if body is not None else None)
    r = urllib.request.Request(BASE + path, data=data, method=method)
    r.add_header("Accept", "application/json")
    if data is not None:
        r.add_header("Content-Type", "application/json")
    try:
        with urllib.request.urlopen(r, timeout=10) as resp:
            texto = resp.read().decode()
            return resp.status, texto
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode()


def caso(nome, cond, detalhe=""):
    print(("ok    " if cond else "FALHA ") + nome + ("" if cond else f"  ({detalhe})"))
    if not cond:
        falhas.append(nome)


def membro_valido(m):
    return (
        isinstance(m, dict)
        and isinstance(m.get("id"), int)
        and isinstance(m.get("name"), str)
        and isinstance(m.get("email"), str)
        and isinstance(m.get("created_at"), str)
        and isinstance(m.get("updated_at"), str)
    )


# espera a aplicação subir
for _ in range(60):
    try:
        if req("GET", "/api/members/1")[0] == 200:
            break
    except Exception:
        pass
    time.sleep(1)

# listar
st, txt = req("GET", "/api/members")
caso("listar: status 200", st == 200, st)
try:
    lista = json.loads(txt)
except ValueError:
    lista = None
caso("listar: array JSON com 50 itens", isinstance(lista, list) and len(lista) == 50, txt[:120])
if isinstance(lista, list) and lista:
    ids = [m.get("id") for m in lista]
    caso("listar: ordem por id decrescente", ids == sorted(ids, reverse=True), ids[:5])
    caso("listar: campos id, name, email, created_at, updated_at", all(membro_valido(m) for m in lista), lista[0])

# buscar
st, txt = req("GET", "/api/members/500")
caso("buscar: status 200", st == 200, st)
try:
    m = json.loads(txt)
except ValueError:
    m = None
caso(
    "buscar: membro 500 correto",
    membro_valido(m) and m["id"] == 500 and m["name"] == "Membro 500" and m["email"] == "membro500@example.com",
    txt[:160],
)
caso("buscar inexistente: 404", req("GET", "/api/members/987654321")[0] == 404)
caso("buscar id não numérico: 400 ou 404", req("GET", "/api/members/abc")[0] in (400, 404))

# cadastrar
email = f"contrato{int(time.time() * 1000)}@example.com"
st, txt = req("POST", "/api/members", {"name": "Contrato", "email": email})
caso("cadastrar: status 200 ou 201", st in (200, 201), f"{st} {txt[:160]}")
try:
    novo = json.loads(txt)
except ValueError:
    novo = None
caso("cadastrar: devolve o membro criado", membro_valido(novo) and novo["name"] == "Contrato" and novo["email"] == email, txt[:160])
if membro_valido(novo):
    st, txt = req("GET", f"/api/members/{novo['id']}")
    caso("cadastrar: membro aparece na busca", st == 200 and json.loads(txt).get("email") == email, f"{st} {txt[:120]}")

# validação
caso("validação: sem name -> 422", req("POST", "/api/members", {"email": "a@example.com"})[0] == 422)
caso("validação: sem email -> 422", req("POST", "/api/members", {"name": "X"})[0] == 422)
caso("validação: email inválido -> 422", req("POST", "/api/members", {"name": "X", "email": "nao-e-email"})[0] == 422)
caso("validação: name com 256 caracteres -> 422", req("POST", "/api/members", {"name": "x" * 256, "email": "b@example.com"})[0] == 422)
caso("validação: name não string -> 422", req("POST", "/api/members", {"name": 123, "email": "c@example.com"})[0] == 422)
st = req("POST", "/api/members", raw=b"{nao e json")[0]
caso("validação: corpo que não é JSON -> 4xx", 400 <= st < 500, st)
caso("rota desconhecida: 404", req("GET", "/api/nao-existe")[0] == 404)

print(f"\n{len(falhas)} falha(s)")
sys.exit(1 if falhas else 0)
