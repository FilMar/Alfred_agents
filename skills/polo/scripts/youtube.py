#!/usr/bin/env python3
# desc: extract the transcript from YouTube URLs: manual Italian, else manual English, else automatic English
# usage: youtube.py <url> [url2 ...]
"""Extract clean transcript from one or more YouTube URLs using youtube_transcript_api."""

import sys
import re
import time
import random
from youtube_transcript_api import YouTubeTranscriptApi
from youtube_transcript_api._errors import CouldNotRetrieveTranscript, NoTranscriptFound


def extract_video_id(url: str) -> str:
    match = re.search(r"(?:v=|youtu\.be/)([A-Za-z0-9_-]{11})", url)
    if not match:
        raise ValueError(f"not a YouTube video URL: {url}")
    return match.group(1)


def fetch_transcript(api: YouTubeTranscriptApi, url: str) -> str:
    video_id = extract_video_id(url)
    tracks = api.list(video_id)
    # Automatic Italian is a machine translation: English is more faithful.
    finders = (
        (tracks.find_manually_created_transcript, "it"),
        (tracks.find_manually_created_transcript, "en"),
        (tracks.find_generated_transcript, "en"),
    )
    for find, language in finders:
        try:
            transcript = find([language]).fetch()
        except NoTranscriptFound:
            continue
        return " ".join(s.text for s in transcript.snippets)
    raise ValueError(f"no manual Italian or English transcript: {url}")


def main():
    if len(sys.argv) < 2:
        print("usage: youtube.py <url> [url2 ...]", file=sys.stderr)
        sys.exit(1)

    urls = sys.argv[1:]
    api = YouTubeTranscriptApi()
    has_error = False

    for i, url in enumerate(urls):
        if len(urls) > 1:
            print(f"=== {url} ===")
        try:
            print(fetch_transcript(api, url))
        except (ValueError, CouldNotRetrieveTranscript) as e:
            print(f"ERROR: {e}", file=sys.stderr)
            has_error = True
        if i < len(urls) - 1:
            time.sleep(random.uniform(0.5, 1.5))

    sys.exit(1 if has_error else 0)


if __name__ == "__main__":
    main()
