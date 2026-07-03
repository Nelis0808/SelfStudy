import requests

USER = "usernam121"
SEARCH = "password"
TAKE_AFTER = 50

def get_repos(user):
    url = f"https://api.github.com/users/{user}/repos"
    r = requests.get(url)
    r.raise_for_status()
    return r.json()

def get_repo_files(repo_full_name):
    url = f"https://api.github.com/repos/{repo_full_name}/git/trees/main?recursive=1"
    r = requests.get(url)
    r.raise_for_status()
    return r.json()["tree"]

def check_file(raw_url):
    r = requests.get(raw_url)
    content = r.text.lower()
    if SEARCH in content:
        idx = content.find(SEARCH)
        if idx != -1:
            snippet = content[idx + len(SEARCH):idx + len(SEARCH) + TAKE_AFTER]
            snippet = snippet.split()
            print(f"{TAKE_AFTER} characters behind {SEARCH} are the words: {snippet}")

def scan():
    repos = get_repos(USER)

    for repo in repos:
        name = repo["name"]
        full_name = repo["full_name"]

        print(f"Scanning repo: {name}")

        try:
            files = get_repo_files(full_name)
        except Exception as e:
            print("Skip repo (no tree/main):", name)
            continue

        for f in files:
            if f["type"] == "blob" and f["path"].endswith(".py"):
                raw_url = f"https://raw.githubusercontent.com/{full_name}/main/{f['path']}"
                check_file(raw_url)

scan()