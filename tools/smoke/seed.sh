#!/bin/sh
# Semeia o daemon de teste: um projeto e um job com uma variável (idempotente por nome).
rpc() {
    curl -s -H "Authorization: Bearer smoke-token" -H 'Content-Type: application/json' \
        -d "$1" http://127.0.0.1:29797/api/rpc
}
project=$(rpc '"ProjectList"' | sed -n 's/.*"id":"\(prj_[A-Z0-9]*\)","infra_host":false,"name":"smoke".*/\1/p' | head -1)
if [ -z "$project" ]; then
    project=$(rpc '{"ProjectCreate":{"name":"smoke","description":"projeto de teste"}}' \
        | sed -n 's/.*"id":"\(prj_[A-Z0-9]*\)".*/\1/p')
fi
if ! rpc "{\"JobList\":{\"project_id\":\"$project\"}}" | grep -q '"name":"backup"'; then
    rpc "{\"JobCreate\":{\"project_id\":\"$project\",\"trigger_service_id\":\"\",\"name\":\"backup\",\"description\":\"job de teste\",\"compose\":\"services:\\n  job:\\n    image: busybox\\n    command: echo oi\\n\",\"main_service\":\"job\",\"env_vars\":[[\"A\",{\"Plain\":\"1\"}]],\"env_comments\":[],\"recurrence\":null}}" >/dev/null
fi
