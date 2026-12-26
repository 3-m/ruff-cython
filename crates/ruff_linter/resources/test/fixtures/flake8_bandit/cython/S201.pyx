# flask-debug-true in various contexts

from flask import Flask

# Python baseline
def py_fn():
    app = Flask(__name__)
    app.run(debug=True)  # S201

# cdef function
cdef void c_fn():
    app = Flask(__name__)
    app.run(debug=True)  # S201

# cpdef function
cpdef void cp_fn():
    app = Flask(__name__)
    app.run(debug=True)  # S201

# cdef class with method
cdef class MyClass:
    def method(self):
        app = Flask(__name__)
        app.run(debug=True)  # S201

# Negative
def ok_fn():
    app = Flask(__name__)
    app.run(debug=False)
