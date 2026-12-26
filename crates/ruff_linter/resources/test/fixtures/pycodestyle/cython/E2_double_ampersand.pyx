# `&&` is C's spelling of `and`, which Cython rejects with a syntax error. The syntax error is the
# only diagnostic: the operator spacing rules add nothing to it.

def both(a, b):
    return a && b
