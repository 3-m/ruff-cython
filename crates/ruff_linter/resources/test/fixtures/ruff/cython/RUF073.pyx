name = "world"
banana = "banana"

# Python baseline - Should trigger
f"{banana}" % banana  # RUF073
f"hello %s" % "world"  # RUF073

# In cdef function
cdef void cdef_func():
    f"{banana}" % banana  # RUF073
    f"hello %s" % "world"  # RUF073

# In cpdef function
cpdef void cpdef_func():
    f"{banana}" % banana  # RUF073
    f"hello %s" % "world"  # RUF073

# In cdef class
cdef class MyClass:
    def method(self):
        f"{banana}" % banana  # RUF073
        f"hello %s" % "world"  # RUF073
