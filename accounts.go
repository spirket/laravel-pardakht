package pardakht

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"log/slog"
	"slices"
	"strings"

	"go.laravel.com/config"
)

// GatewayAccount is one account at a gateway, as the application keeps it, for
// example in a table that its admins edit. [Pardakht.GatewaysUsing] takes a
// function that returns these.
type GatewayAccount struct {
	// Name is the account's own name, which each payment keeps. Never give it to
	// another account.
	Name string
	// Driver is the gateway, such as "zarinpal".
	Driver string
	// Settings has the gateway's settings by the end of their variables, such as
	// "merchant_id" for ZARINPAL_MERCHANT_ID.
	Settings map[string]string
	// Active is whether the account takes new payments. Those that started can
	// still be verified and refunded without it.
	Active bool
	// Priority orders the accounts: the lowest number goes first.
	Priority int
	// Limit is the most that one payment may have. Zero is no limit.
	Limit Money
}

// Drivers makes the gateways of accounts, by the names in
// [GatewayAccount.Driver]. The package drivers has all gateways, and an
// application adds its own:
//
//	gateways := drivers.All()
//	gateways["mine"] = func(name string) pardakht.Gateway { return &mine.Gateway{Name: name} }
type Drivers map[string]func(name string) Gateway

// GatewaysUsing takes the accounts from the application, for example from a
// table that its admins edit, and not from the environment. accounts is called
// once in each operation, and its answer is never kept, so a change works at once.
// When it returns no accounts, the gateways of [New] are used.
func (p *Pardakht) GatewaysUsing(drivers Drivers, accounts func(ctx context.Context) ([]GatewayAccount, error)) *Pardakht {
	p.drivers, p.accounts = drivers, accounts

	return p
}

// opened is a gateway that is ready, with the limit of its account.
type opened struct {
	gateway Gateway
	info    Info
	driver  string // of an account of the application
	active  bool
	err     error // why its settings are wrong
}

// among has the gateways of one operation.
type among struct {
	all   []*opened
	given bool // the application gave them
	err   error
}

// ask returns the accounts that the application has now, or the gateways of New.
func (p *Pardakht) ask(ctx context.Context) among {
	if p.accounts == nil {
		return p.own()
	}
	accounts, err := p.accounts(ctx)
	if err != nil {
		return among{err: fmt.Errorf("the accounts can't be read: %w", err)}
	}
	if len(accounts) == 0 {
		return p.own()
	}

	accounts = slices.Clone(accounts)
	slices.SortStableFunc(accounts, func(a, b GatewayAccount) int { return cmp.Compare(a.Priority, b.Priority) })
	found := among{given: true}
	names := map[string]bool{}
	for _, account := range accounts {
		if account.Name == "" || names[account.Name] {
			return among{err: fmt.Errorf("pardakht: two accounts have the name %q, or it is empty", account.Name)}
		}
		names[account.Name] = true
		one := p.open(account)
		if one.err != nil && account.Active {
			// It must not stop the other accounts.
			slog.ErrorContext(ctx, "pardakht: an account is left out", "gateway", account.Name, "error", one.err)
		}
		found.all = append(found.all, one)
	}

	return found
}

// own returns the gateways of New.
func (p *Pardakht) own() among {
	var found among
	for _, gateway := range p.gateways {
		found.all = append(found.all, &opened{gateway: gateway, info: gateway.Info(), active: true})
	}

	return found
}

func (p *Pardakht) open(account GatewayAccount) *opened {
	one := &opened{info: Info{Name: account.Name}, driver: account.Driver, active: account.Active}
	make := p.drivers[account.Driver]
	if make == nil {
		one.err = fmt.Errorf("pardakht: there is no driver %q", account.Driver)
		return one
	}
	// Only what the account has: a setting that it lacks must not come from the
	// environment, which can be of another account.
	settings := map[string]string{"APP_ENV": p.appEnv}
	for name, value := range account.Settings {
		settings[envName(account.Name)+"_"+strings.ToUpper(name)] = value
	}
	env := config.NewEnv(settings)
	one.gateway = make(account.Name)
	if one.err = errors.Join(one.gateway.Configure(env), env.Err()); one.err != nil {
		return one
	}
	one.info = one.gateway.Info()
	if limit := account.Limit; limit.rials > 0 && (one.info.Max.rials == 0 || limit.rials < one.info.Max.rials) {
		one.info.Max = limit
	}

	return one
}

// active returns the gateways that take new payments.
func (a among) active() []*opened {
	var active []*opened
	for _, one := range a.all {
		if one.active && one.err == nil {
			active = append(active, one)
		}
	}

	return active
}

// find returns the gateway of an operation.
func (p *Pardakht) find(a among, op Operation, name string, amount Money) (*opened, error) {
	if a.err != nil {
		return nil, a.err
	}
	if op.continues() {
		return p.of(a, name)
	}
	if name == "" && !a.given {
		name = p.config.Default
	}

	active := a.active()
	if name != "" {
		if i := slices.IndexFunc(active, func(one *opened) bool { return one.info.Name == name }); i >= 0 {
			return active[i], nil
		}
		active = slices.DeleteFunc(active, func(one *opened) bool { return one.driver != name })
	} else if payments := slices.DeleteFunc(slices.Clone(active), func(one *opened) bool { return one.info.Kind == Services }); len(payments) > 0 {
		active = payments
	}
	if len(active) == 0 {
		if name == "" {
			return nil, Fail(Unsupported, "", "no gateway is active")
		}

		return nil, Fail(Unsupported, "", "no active gateway has this name")
	}

	return active[max(slices.IndexFunc(active, func(one *opened) bool { return one.info.takes(amount) }), 0)], nil
}

// of returns the gateway of a payment that started. Its account can be turned off
// since then, or be one of New from before the application gave its own.
func (p *Pardakht) of(a among, name string) (*opened, error) {
	for _, one := range slices.Concat(a.all, p.own().all) {
		if one.info.Name == name {
			return one, one.err
		}
	}

	return nil, Fail(Unsupported, "", "no gateway has this name")
}
