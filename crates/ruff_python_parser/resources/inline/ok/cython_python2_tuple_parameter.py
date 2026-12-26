# parse_options: {"mode": "cython"}
def unpack((left, right)):
    return left
@decorator
def unpack_default(x, (a, b)=(1, 2)):
    return a
def typed((int, double) pair):
    return pair
