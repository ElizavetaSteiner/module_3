# Blog

Полноценная система блога на Rust с HTTP API и gRPC сервисом. Система включает регистрацию и аутентификацию пользователей через JWT-токены, что позволяет защитить операции создания, редактирования и удаления постов.


## 📋 Оглавление
- [Архитектура](#архитектура)
- [Установка и запуск](#установка-и-запуск)

## Архитектура
Cargo workspace включает: 
   - веб-сервер с HTTP и gRPC API,
   - клиентскую библиотеку,
   - CLI-клиент,
   - WASM-фронтенд.

### 1. server

Основной backend сервиса.

#### Что делает:

- реализует REST API (Actix Web)
- реализует gRPC API (Tonic)
- обрабатывает бизнес-логику
- работает с PostgreSQL
- выполняет аутентификацию через JWT

#### Внутренняя структура:

- domain — сущности (User, Post)
- application — сервисы (AuthService, BlogService)
- data — репозитории (Postgres)
- presentation — HTTP и gRPC обработчики
- infrastructure — JWT, config, logging, database

### 2. client
Клиентская библиотека для взаимодействия с сервером. Используется CLI.

#### Что делает:
- создает единую обертку для всех HTTP и gRPC запросов

#### Внутренняя структура:
- grpc-client
- http-client
- lib (BlogClient)

### 3. cli

Командная строка для работы с сервисом.

#### Что делает:
- позволяет регистрироваться и логиниться, создавать, получать, редактировать и удалять посты
- использует клиентскую библиотеку

### 4. wasm
Веб-интерфейс приложения, реализованный с использованием Leptos.

#### Что делает:
- предоставляет UI для пользователя (браузер)
- отправляет HTTP-запросы к серверу

#### Внутренняя структура:
- http — слой взаимодействия с backend API
- components/ — содержит формы, пагинацию, отображение списка постов
- app — главный компонент приложения


## Установка и запуск
### 1. Настроить PostgreSQL
#### Установка PostgreSQL
Linux (Ubuntu)
```
sudo apt update
sudo apt install postgresql postgresql-contrib
```
macOS (через Homebrew)
```
brew install postgresql
brew services start postgresql
```
Windows

Скачать установщик:
https://www.postgresql.org/download/windows/

(во время установки запомни пароль для пользователя postgres)

#### Запуск сервера
Linux
```
sudo systemctl start postgresql
```
macOS
```
brew services start postgresql
```
#### Подключение к PostgreSQL
```
psql -U postgres
```
(на Linux может понадобиться:)
```
sudo -u postgres psql
```
#### Создание базы данных
```
CREATE DATABASE blog_api;
```
#### Пример строки подключения
```
postgres://postgres:postgres@127.0.0.1:5432/blog_api
```

### 2. Установить Trunk
```
cargo install trunk
```

### 3. Генерация JWT ключа
Простой способ:
```
openssl rand -base64 32
```

### 4. Задать переменные окружения
Для этого в `blog-project/blog-server/` необходимо создать `.env` по примеру `blog-project/blog-server/.env.example`

### 5. Запуск бэкенда (сервера)
```
cd blog-server/
cargo run
```

Запуск фронтенда
```
cd blog-wasm/
trunk serve --open
```
Важно, чтобы порт совпадал с указанным для `CORS_ORIGINS` в `.env`.
Можно указать явно:
```
trunk serve --port 3000 --open
```

## Использование CLI
1. Запустить сервер (см. выше инструкцию)
2. CLI
```
cd blog-cli
cargo run -- <command>
```
### Примеры использования:

    register --username "ivan" --email "ivan@example.com" --password "secret123".
    login --username "ivan" --password "secret123".
    create --title "Мой первый пост" --content "Содержание".
    --grpc create --title "Мой первый пост" --content "Содержание" (для gRPC).
    get --id 1.
    update --id 1 --title "Обновлённый заголовок" --content "Содержание".
    delete --id 1.
    list --limit 20 --offset 0.