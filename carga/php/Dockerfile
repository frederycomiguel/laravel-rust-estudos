FROM dunglas/frankenphp:php8.4
RUN install-php-extensions pdo_pgsql opcache pcntl
WORKDIR /app
COPY . /app
