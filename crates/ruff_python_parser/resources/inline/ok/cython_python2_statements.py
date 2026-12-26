# parse_options: {"mode": "cython"}
def f(x, d):
    print >>out, "message"
    raise ValueError, "message"
    print(x)
    raise ValueError("message")
