# Kanilist

**Kanilist** is a lightweight CLI tool written in Rust that allows you to export your (or anyone's) **Anime** or **Manga** lists from [AniList](https://anilist.co) into a clean, readable text file.

It interacts with the AniList GraphQL API to fetch lists (like "Watching", "Completed", "Planning"), sorts them by category, and prioritizes English titles.

## Features

* **Interactive CLI:** Prompts for username and content type.
* **Dual Mode:** Supports both **Anime** and **Manga** export.
* **Smart Titles:** Automatically prefers English titles, falling back to Romaji if an English title isn't available.
* **Organized Output:** Generates a `list.txt` file grouped by your specific list categories.

##  Tech Stack

* **Language:** [Rust](https://www.rust-lang.org/)
* **HTTP Client:** `reqwest` (blocking)
* **Serialization:** `serde` & `serde_json`
* **API:** [AniList GraphQL API](https://github.com/AniList/ApiV2-GraphQL-Docs)

## Installation & Setup

1.  **Clone the repository:**
    ```bash
    git clone [https://codeberg.org/Akin-Selcuk/kanilist.git](https://codeberg.org/Akin-Selcuk/kanilist.git)
    cd kanilist
    ```

2.  **Build the project:**
    ```bash
    cargo build --release
    ```

##  Usage

1.  **Run the application:**
    ```bash
    cargo run
    ```

2.  **Follow the prompts:**
    * **Username:** Enter your public AniList username.
    * **Mode:** Enter `a` for Anime or `m` for Manga.

3.  **View the results:**
    Check the newly created `list.txt` file in your project directory:
    ```text
    === Watching ===
    - One Piece
    - Jujutsu Kaisen

    === Planning ===
    - Tokyo Ghoul
    ```

## 🤝 Contributing

Contributions are welcome! If you want to add features, feel free to fork and submit a pull request.

## 📄 License

[MIT](LICENSE)