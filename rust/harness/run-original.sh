#!/bin/sh
# Starts the Python app the way the production image does, on $PORT.
cd /src && exec gunicorn --worker-class gevent --workers 1 --timeout 420 --bind "127.0.0.1:${PORT:-5000}" app:app
