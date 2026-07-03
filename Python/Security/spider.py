from urllib.parse import urljoin

import requests
from bs4 import BeautifulSoup

from config import INPUT_FILE, SPIDER_LIMIT, SPIDER_TIMEOUT, SPIDER_ALLOW_REDIRECTS

def spider_urls(url: str, keywords: list[str], limit: int = 20):
    visited_urls: set[str] = set()

    def spider_urls_helper(url: str, keywords: list[str], limit):
        if len(visited_urls) >= limit:
            return

        try: # Error handling
            response = requests.get(url, timeout=SPIDER_TIMEOUT, allow_redirects=SPIDER_ALLOW_REDIRECTS)
        except requests.RequestException as e:
            print(f"Request failed {url}: {e}")
            return
        if response.status_code != 200:
            print(f"Failed with code {response.status_code}: {url}")
            return

        soup = BeautifulSoup(response.content, "html.parser")

        # Find all links on the page and recursively visit them
        for tag in soup.find_all("a"):
            if len(visited_urls) >= limit:
                return
            # Get all the href attributes (the URLs) from the <a> tags
            href = tag.get("href")
            if not href:
                continue

            # If the href is a relative URL, join it with the base URL to get the full URL
            url_join = urljoin(url, href) # type:ignore
            if url_join in visited_urls:
                continue
            if not any(keyword in url_join for keyword in keywords):
                continue

            visited_urls.add(url_join)
            print(f"{len(visited_urls)}. {url_join}")
            spider_urls_helper(url_join, keywords, limit)

    spider_urls_helper(url, keywords, limit)

    return visited_urls

if __name__ == "__main__":
    visited_urls = spider_urls("https://www.scrapethissite.com/", ["lessons", "pages"], limit=SPIDER_LIMIT)

    with open(INPUT_FILE, "w", encoding="utf-8") as file:
        file.write("\n".join(sorted(visited_urls)))