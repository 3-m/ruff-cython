# parse_options: {"mode": "cython"}
def f(x, d):
    print x
    print "x"
    print x, y
    exec "c"
    exec "y = 1" in d
    if x: print "inline"
    y = 1
