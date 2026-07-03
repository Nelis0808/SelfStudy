import requests

from config import INPUT_FILE

def filter_urls(out_file):
    with open(INPUT_FILE, 'r') as file:
        url2 = file.read().splitlines()
        print(url2[0])

    good_urls: list[str] = []
    bad_urls : list[tuple[str,str]]  = []

    for i, url in enumerate(url2):
        print(f"Trying: {i+1:3}. {url}")
        try:
            reponse = requests.head(url, allow_redirects=True)
            if reponse.status_code == 200:
                good_urls.append(url)
            else:
                bad_urls.append((url, f"Failed with response code: {reponse.status_code}"))
        except:
            bad_urls.append((url, "Failed head requests"))
    
    with open(out_file, 'w') as file:
        file.write('\n'.join(good_urls))

    print(f"Saved good urls to {out_file}, total = {len(good_urls)}")
    print(f"Bad urls: {bad_urls}") if bad_urls else print("No bad urls found!")

if __name__ == "__main__":
    out_file = "filtered_urls.txt"
    filter_urls(out_file)
