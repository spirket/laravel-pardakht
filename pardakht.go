package pardakht

import (
	"context"
	"errors"
	"fmt"
	"slices"
	"strings"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/config"
)

// Pardakht is the package with its gateways.
type Pardakht struct {
	config   Config
	change   []func(*Config)
	gateways []Gateway
	drivers  Drivers
	accounts func(ctx context.Context) ([]GatewayAccount, error)
	appEnv   string
}

// Config has the settings, which come from the environment.
type Config struct {
	// Default is the gateway of an order that names none. PARDAKHT_GATEWAY
	// sets it, and it is the first gateway that takes the amount otherwise.
	// Accounts of [Pardakht.GatewaysUsing] go by their priority instead.
	Default string
	// Timeout is how long one request to a gateway may take. PARDAKHT_TIMEOUT
	// sets its seconds.
	Timeout time.Duration
	// LogBodies adds what is sent and received to the log, without the
	// secrets. PARDAKHT_LOG_BODIES sets it.
	LogBodies bool
	// Store keeps payments and their events in two tables. PARDAKHT_STORE sets
	// it. Copy their migration into the application first, with
	// "pardakht:publish migrations".
	Store bool
}

// New returns the package with the gateways that the application uses. The
// same kind of gateway can be there twice under two names. It needs none when
// [Pardakht.GatewaysUsing] gives the accounts.
func New(gateways ...Gateway) *Pardakht { return &Pardakht{gateways: gateways} }

// Configure changes the settings after they are read from the environment.
func (p *Pardakht) Configure(change func(*Config)) *Pardakht {
	p.change = append(p.change, change)

	return p
}

// Register adds the package to an application.
func (p *Pardakht) Register(app *laravel.Registrar) error {
	env := app.Env()
	named := map[string]bool{}
	for _, gateway := range p.gateways {
		if err := gateway.Configure(env); err != nil {
			return err
		}
		name := gateway.Info().Name
		if named[name] {
			return fmt.Errorf("pardakht: two gateways have the name %q", name)
		}
		named[name] = true
	}
	if len(p.gateways) == 0 && p.accounts == nil {
		return fmt.Errorf("pardakht: New needs a gateway, or the accounts of GatewaysUsing")
	}

	p.appEnv = env.String("APP_ENV", "production")
	p.config = Config{
		Default:   env.String("PARDAKHT_GATEWAY"),
		Timeout:   time.Duration(env.Int("PARDAKHT_TIMEOUT", 30)) * time.Second,
		LogBodies: env.Bool("PARDAKHT_LOG_BODIES", false),
		Store:     env.Bool("PARDAKHT_STORE", false),
	}
	for _, change := range p.change {
		change(&p.config)
	}
	if p.config.Default != "" && !named[p.config.Default] {
		return fmt.Errorf("pardakht: the default gateway %q is not in New", p.config.Default)
	}
	app.Commands(publish{app.Config()})
	app.Services(p)

	return nil
}

func from(ctx context.Context) *Pardakht { return laravel.ServicesOf[*Pardakht](ctx) }

// Settings reads a gateway's settings from variables that start with the
// gateway's name: SHOP2_MERCHANT_ID for a gateway with the name shop2.
type Settings struct {
	env     *config.Env
	prefix  string
	missing []string
	wrong   []string
}

// ReadSettings returns the settings of the gateway with this name.
func ReadSettings(env *config.Env, name string) *Settings {
	return &Settings{env: env, prefix: envName(name) + "_"}
}

// Require sets each field that is empty from its variable. [Settings.Err]
// tells which had none.
func (s *Settings) Require(fields map[string]*string) *Settings {
	for name, field := range fields {
		s.Optional(name, field, "")
		if *field == "" {
			s.missing = append(s.missing, s.prefix+name)
		}
	}

	return s
}

// RequireAny is [Settings.Require] for a gateway with several services: each
// group of fields must be whole or empty, and one of them whole.
func (s *Settings) RequireAny(groups ...map[string]*string) *Settings {
	any := false
	for _, group := range groups {
		before := len(s.missing)
		s.Require(group)
		if len(s.missing)-before == len(group) {
			s.missing = s.missing[:before] // the application doesn't use it
		} else {
			any = true
		}
	}
	if !any {
		s.Require(groups[0])
	}

	return s
}

// Optional sets field from its variable, or to fallback, when it is empty.
func (s *Settings) Optional(name string, field *string, fallback string) *Settings {
	if *field == "" {
		*field = s.env.String(s.prefix+name, fallback)
	}

	return s
}

// Bool returns a variable that is true or false.
func (s *Settings) Bool(name string) bool { return s.env.Bool(s.prefix+name, false) }

// PayerChecks sets field from the variable PAYER_CHECKS, a list such as
// "national_code,cards". It is for a gateway that checks the payer only after it
// turned that on for the shop's account, and can has the checks that it has.
func (s *Settings) PayerChecks(field *[]PayerCheck, can ...PayerCheck) *Settings {
	if *field == nil {
		for _, name := range s.env.List(s.prefix + "PAYER_CHECKS") {
			*field = append(*field, PayerCheck(name))
		}
	}
	for _, check := range *field {
		if !slices.Contains(can, check) {
			s.wrong = append(s.wrong, fmt.Sprintf("pardakht: %sPAYER_CHECKS can't have %q, only %q", s.prefix, check, can))
		}
	}

	return s
}

// Err returns an error with the required variables that are not set.
func (s *Settings) Err() error {
	if len(s.wrong) > 0 {
		return errors.New(s.wrong[0])
	}
	if len(s.missing) == 0 {
		return nil
	}
	slices.Sort(s.missing)

	return fmt.Errorf("pardakht: set %s in .env", strings.Join(s.missing, ", "))
}

func envName(name string) string { return strings.ToUpper(strings.ReplaceAll(name, "-", "_")) }
