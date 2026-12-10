package main

import (
	"context"
	"encoding/json"
	"errors"
	"io"
	"log"
	"net/http"
	"os"
	"regexp"
	"strconv"
	"time"
	"unicode/utf8"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

const timeLayout = "2006-01-02T15:04:05.000000Z"

var emailRe = regexp.MustCompile(`^[A-Za-z0-9.!#$%&'*+/=?^_{|}~-]+@[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?(?:\.[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?)+$`)

type member struct {
	ID        int64  `json:"id"`
	Name      string `json:"name"`
	Email     string `json:"email"`
	CreatedAt string `json:"created_at"`
	UpdatedAt string `json:"updated_at"`
}

type server struct {
	db *pgxpool.Pool
}

const cols = "id, name, email, created_at, updated_at"

func scanMember(row pgx.Row) (member, error) {
	var m member
	var c, u time.Time
	if err := row.Scan(&m.ID, &m.Name, &m.Email, &c, &u); err != nil {
		return m, err
	}
	m.CreatedAt = c.UTC().Format(timeLayout)
	m.UpdatedAt = u.UTC().Format(timeLayout)
	return m, nil
}

func writeJSON(w http.ResponseWriter, status int, v any) {
	b, err := json.Marshal(v)
	if err != nil {
		status, b = http.StatusInternalServerError, []byte(`{"error":"erro interno"}`)
	}
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	_, _ = w.Write(b)
}

func writeErr(w http.ResponseWriter, status int, msg string) {
	writeJSON(w, status, map[string]string{"error": msg})
}

func (s *server) list(w http.ResponseWriter, r *http.Request) {
	rows, err := s.db.Query(r.Context(), "SELECT "+cols+" FROM members ORDER BY id DESC LIMIT 50")
	if err != nil {
		writeErr(w, http.StatusInternalServerError, "erro interno")
		return
	}
	defer rows.Close()
	out := make([]member, 0, 50)
	for rows.Next() {
		m, err := scanMember(rows)
		if err != nil {
			writeErr(w, http.StatusInternalServerError, "erro interno")
			return
		}
		out = append(out, m)
	}
	if rows.Err() != nil {
		writeErr(w, http.StatusInternalServerError, "erro interno")
		return
	}
	writeJSON(w, http.StatusOK, out)
}

func (s *server) show(w http.ResponseWriter, r *http.Request) {
	id, err := strconv.ParseInt(r.PathValue("id"), 10, 64)
	if err != nil {
		writeErr(w, http.StatusBadRequest, "id inválido")
		return
	}
	m, err := scanMember(s.db.QueryRow(r.Context(), "SELECT "+cols+" FROM members WHERE id = $1", id))
	if errors.Is(err, pgx.ErrNoRows) {
		writeErr(w, http.StatusNotFound, "não encontrado")
		return
	}
	if err != nil {
		writeErr(w, http.StatusInternalServerError, "erro interno")
		return
	}
	writeJSON(w, http.StatusOK, m)
}

func (s *server) create(w http.ResponseWriter, r *http.Request) {
	body, err := io.ReadAll(io.LimitReader(r.Body, 1<<20))
	if err != nil {
		writeErr(w, http.StatusBadRequest, "corpo inválido")
		return
	}
	var in map[string]any
	if err := json.Unmarshal(body, &in); err != nil || in == nil {
		writeErr(w, http.StatusBadRequest, "corpo deve ser um JSON objeto")
		return
	}
	name, ok := in["name"].(string)
	if !ok || name == "" {
		writeErr(w, http.StatusUnprocessableEntity, "name é obrigatório e deve ser texto")
		return
	}
	if utf8.RuneCountInString(name) > 255 {
		writeErr(w, http.StatusUnprocessableEntity, "name deve ter até 255 caracteres")
		return
	}
	email, ok := in["email"].(string)
	if !ok || email == "" {
		writeErr(w, http.StatusUnprocessableEntity, "email é obrigatório e deve ser texto")
		return
	}
	if utf8.RuneCountInString(email) > 255 || !emailRe.MatchString(email) {
		writeErr(w, http.StatusUnprocessableEntity, "email inválido")
		return
	}
	m, err := scanMember(s.db.QueryRow(r.Context(),
		"INSERT INTO members (name, email) VALUES ($1, $2) RETURNING "+cols, name, email))
	if err != nil {
		writeErr(w, http.StatusInternalServerError, "erro interno")
		return
	}
	writeJSON(w, http.StatusCreated, m)
}

func main() {
	url := os.Getenv("DATABASE_URL")
	if url == "" {
		url = "postgres://postgres:carga@db:5432/laravel"
	}
	port := os.Getenv("PORT")
	if port == "" {
		port = "8000"
	}
	cfg, err := pgxpool.ParseConfig(url)
	if err != nil {
		log.Fatal(err)
	}
	max := 40
	if v, err := strconv.Atoi(os.Getenv("DB_MAX_CONNECTIONS")); err == nil && v > 0 {
		max = v
	}
	cfg.MaxConns = int32(max)
	cfg.MinConns = int32(max)
	pool, err := pgxpool.NewWithConfig(context.Background(), cfg)
	if err != nil {
		log.Fatal(err)
	}
	defer pool.Close()

	s := &server{db: pool}
	mux := http.NewServeMux()
	mux.HandleFunc("GET /api/members", s.list)
	mux.HandleFunc("GET /api/members/{id}", s.show)
	mux.HandleFunc("POST /api/members", s.create)
	mux.HandleFunc("/", func(w http.ResponseWriter, r *http.Request) {
		writeErr(w, http.StatusNotFound, "rota não encontrada")
	})

	srv := &http.Server{
		Addr:              "0.0.0.0:" + port,
		Handler:           mux,
		ReadHeaderTimeout: 10 * time.Second,
	}
	log.Fatal(srv.ListenAndServe())
}
