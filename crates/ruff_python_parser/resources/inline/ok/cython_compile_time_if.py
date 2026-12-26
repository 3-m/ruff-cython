# parse_options: {"mode": "cython"}
IF WINDOWS:
    pass
ELIF POSIX:
    IF HAVE_EPOLL:
        pass
    ELSE:
        pass
ELIF OTHER:
    pass
ELSE:
    pass
