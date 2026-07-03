# =========================================================================
# TOPIC: File Uploads
# GROUP: Language specifics
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#file-uploads
#
# Flask makes handling uploaded files straightforward via
# request.files. The matching HTML <form> MUST include
# enctype="multipart/form-data", or the browser will not actually send
# the file bytes at all - only the filename would arrive (or nothing).
#
# A minimal working upload form is shipped alongside this file as
# "langspec_06_file_uploads_form.html" (open it directly, or serve it
# from a route as shown below) since a browser <form> is the other
# technology genuinely required to demonstrate this topic.
# =========================================================================

import os
from flask import Flask, request
from werkzeug.utils import secure_filename

app = Flask(__name__)

# Folder where uploaded files will actually be written. Created next to
# this script the first time the app starts, purely for this demo.
UPLOAD_FOLDER = os.path.join(os.path.dirname(__file__), "uploaded_files_demo")
os.makedirs(UPLOAD_FOLDER, exist_ok=True)


@app.route("/upload-form")
def upload_form():
    # Serve the companion HTML form file so you can try this end to
    # end without needing a separate templates/ folder.
    form_path = os.path.join(
        os.path.dirname(__file__), "langspec_06_file_uploads_form.html"
    )
    with open(form_path, "r", encoding="utf-8") as f:
        return f.read()


@app.route("/upload", methods=["GET", "POST"])
def upload_file():
    if request.method == "POST":
        # request.files behaves like a dict; each key matches the
        # "name" attribute of an <input type="file"> in the form.
        f = request.files["the_file"]

        # f.filename is whatever name the file had on the VISITOR's
        # computer. Never trust it directly (it can be forged, and may
        # contain path characters like "../../etc/passwd"). Always run
        # it through secure_filename() before using it to build a path
        # on your server's filesystem.
        if f.filename is not None:
            safe_name = secure_filename(f.filename)

        # .save() writes the uploaded file's contents to disk.
        destination = os.path.join(UPLOAD_FOLDER, safe_name)
        f.save(destination)

        return f"Saved upload as: {safe_name}"
    # GET falls through to a simple link back to the form.
    return "<a href='/upload-form'>Go to upload form</a>"


# Run with:
#     $ flask --app langspec_06_file_uploads run
#
#   GET  /upload-form -> shows a real <form enctype="multipart/form-data">
#   POST /upload       -> saves the file into uploaded_files_demo/
