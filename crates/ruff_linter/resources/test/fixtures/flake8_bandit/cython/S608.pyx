# hardcoded-sql-expression in various contexts

# Python baseline
def py_fn():
    user_input = "admin"
    query = "SELECT * FROM users WHERE name = %s" % user_input  # S608

# cdef function
cdef void c_fn():
    user_input = "admin"
    query = "SELECT * FROM users WHERE name = %s" % user_input  # S608

# cpdef function
cpdef void cp_fn():
    user_input = "admin"
    query = "SELECT * FROM users WHERE name = %s" % user_input  # S608

# cdef class with method
cdef class MyClass:
    def method(self):
        user_input = "admin"
        query = "SELECT * FROM users WHERE name = %s" % user_input  # S608

# Negative
def ok_fn():
    query = "SELECT * FROM users"
