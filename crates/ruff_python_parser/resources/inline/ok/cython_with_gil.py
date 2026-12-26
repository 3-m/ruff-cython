# parse_options: {"mode": "cython"}
with nogil:
    compute()
with gil:
    callback()
with nogil(release):
    compute()
with nogil, gil:
    pass
