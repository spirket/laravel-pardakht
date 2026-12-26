package pardakht

import (
	"fmt"
	"strconv"
)

// Money is an amount in rials. [Rial] and [Toman] make one, so that no amount
// is ever without its unit. JSON has it as a number of rials.
type Money struct{ rials int64 }

// Rial returns an amount of n rials.
func Rial(n int64) Money { return Money{n} }

// Toman returns an amount of n tomans, which is ten times as many rials.
func Toman(n int64) Money { return Money{n * 10} }

// Rial returns the amount in rials.
func (m Money) Rial() int64 { return m.rials }

// Toman returns the amount in whole tomans, without the rials that are left.
func (m Money) Toman() int64 { return m.rials / 10 }

// String returns the amount with its unit, such as "2500000 IRR".
func (m Money) String() string { return strconv.FormatInt(m.rials, 10) + " IRR" }

// MarshalText writes the amount as a number of rials.
func (m Money) MarshalText() ([]byte, error) { return strconv.AppendInt(nil, m.rials, 10), nil }

// MarshalJSON writes the amount as a number of rials.
func (m Money) MarshalJSON() ([]byte, error) { return m.MarshalText() }

// UnmarshalJSON reads a number of rials.
func (m *Money) UnmarshalJSON(data []byte) error {
	rials, err := strconv.ParseInt(string(data), 10, 64)
	if err != nil {
		return fmt.Errorf("pardakht: %q is not a number of rials", data)
	}
	m.rials = rials

	return nil
}
