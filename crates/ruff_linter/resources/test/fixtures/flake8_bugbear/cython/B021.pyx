VARIABLE = "world"

# Python case: f-string as docstring
def foo1():
    f"""hello {VARIABLE}!"""  # B021

# Cython case: f-string as docstring in cdef class
cdef class Bar:
    def method(self):
        f"""hello {VARIABLE}!"""  # B021

# Cython case: f-string as docstring in cpdef function
cpdef void cpdef_with_fstring():
    f"""hello {VARIABLE}!"""  # B021

# Cython case: f-string as docstring in cdef function
cdef void cdef_with_fstring():
    f"""hello {VARIABLE}!"""  # B021

# OK case: regular docstring
def foo2():
    """hello world!"""

# OK case: regular string in f-string
def foo3():
    x = f"hello {VARIABLE}!"
