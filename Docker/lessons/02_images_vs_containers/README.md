# Lesson 2 — Images vs. Containers, and the commands you'll live in

This lesson reuses the same tiny app from Lesson 1, but this time
you'll trace exactly what happens to images and containers as you run
commands, using `docker ps` and `docker images` to actually see it.

## The commands

| Command | What it does |
|---|---|
| `docker build -t myapp .` | Read the Dockerfile in `.`, build an image, tag it `myapp` |
| `docker images` | List images you've built or pulled |
| `docker run myapp` | Start a new container from an image |
| `docker run --rm myapp` | ...and auto-delete the container when it exits |
| `docker ps` | List **running** containers |
| `docker ps -a` | List **all** containers, including stopped ones |
| `docker logs <container>` | See a container's output after the fact,  docker ps -a and then under NAMES | 
| `docker exec -it <container> bash` | Open a shell *inside* a running container |
| `docker stop <container>` | Stop a running container |
| `docker rm <container>` | Delete a stopped container |
| `docker rmi <image>` | Delete an image |

## TRY THIS — trace it yourself

```bash
cd 02_images_vs_containers

# 1. Build the image
docker build -t images-demo .
docker images
# ^ you'll see "images-demo" in the list — this is the recipe result,
#   not anything running yet.

# 2. Run it WITHOUT --rm
docker run images-demo
docker ps -a
# ^ the container is now STOPPED but still exists (its logs, its exit
#   code, everything is still there). Note its container ID or name.

# 3. See its logs after the fact
docker logs <container_id_or_name>

# 4. Run it again
docker run images-demo
docker ps -a
# ^ now you have TWO stopped containers, from the SAME image. Every
#   `docker run` creates a new container — the image is reused, not
#   consumed.

# 5. Clean up
docker rm $(docker ps -aq --filter ancestor=images-demo)
docker rmi images-demo
```

## Why `--rm` matters in practice

Forgetting `--rm` during development means stopped containers pile up
silently. `docker ps -a` after a day of work will surprise you. A
simple habit: use `--rm` any time you're running something short-lived
and don't need to inspect it afterward — like in lesson 1's examples.

## Getting a shell inside a running container

Useful for debugging — "why isn't this working inside the container
specifically?"

```bash
docker run -d --name shell-demo images-demo tail -f /dev/null
docker exec -it shell-demo bash
# now you're INSIDE the container's filesystem. Try: ls /app
exit
docker rm -f shell-demo
```

(The `tail -f /dev/null` trick just keeps the container alive so
there's something to `exec` into — normally your `CMD` would keep it
busy on its own, e.g. a web server.)

**NEXT:** `03_dockerfile_layers_caching` — why the *order* of lines in
a Dockerfile changes how fast your builds are.
