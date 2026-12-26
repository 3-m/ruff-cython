# Test PLR1708: Stop iteration return

# Python generator with raise StopIteration (should fire)
def python_gen():
    yield 1
    yield 2
    raise StopIteration  # PLR1708

# Python generator function (should fire)
def another_gen():
    yield 10
    raise StopIteration  # PLR1708

# Cython - regular Python method in a class that generates (should fire)
class MyClass:
    def gen_method(self):
        yield 1
        yield 2
        raise StopIteration  # PLR1708

# Correct usage - return instead of raise StopIteration (should not fire)
def correct_gen():
    yield 1
    yield 2
    return  # correct

# Non-generator with StopIteration (should not fire - not a generator)
def regular_func():
    raise StopIteration  # not inside generator

# Nested generator (should fire on inner)
def outer_gen():
    def inner_gen():
        yield 1
        raise StopIteration  # PLR1708
    yield from inner_gen()

# not-applicable(cdef): cython error "'yield' not supported here"

# not-applicable(cpdef): cython error "'yield' not supported here"

# cdef class with generator method
cdef class CdefGenClass:
    def gen_method(self):
        yield 1
        raise StopIteration  # PLR1708
