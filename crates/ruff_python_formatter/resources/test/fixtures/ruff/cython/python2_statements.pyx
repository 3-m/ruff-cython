# `raise E, v` is kept as written; the code around it is still formatted.
def report(x,y):
    print >>stream, "message"
    raise ValueError,   "message"

# `except ValueError, error:` keeps its comma, which unlike `as` leaves `error` bound after the
# handler.
def parse(text):
    try:
        return int(text)
    except ValueError,   error:
        pass
    except (KeyError,IndexError),error:
        pass
    return error

# The comma form also accepts an assignment target other than a name.
cdef class Parser:
    def parse(self, text, errors):
        try:
            return int(text)
        except ValueError,   self.error:
            pass
        except (KeyError,IndexError),errors[0]:
            pass
        except TypeError,(errors[1],self.error):
            pass
        except OverflowError,[first,*rest]:
            pass
        except ArithmeticError, (  # target comment
            self.error
        ):
            pass
