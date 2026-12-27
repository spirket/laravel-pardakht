package pardakht

import (
	"context"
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
	named    map[string]Gateway
}

// Config has the settings, which come from the environment.
type Config struct {
	// Default is the gateway of an order that names none. PARDAKHT_GATEWAY
	// sets it, and it is the first gateway that takes payments otherwise.
	Default string
	// Timeout is how long one request to a gateway may take. PARDAKHT_TIMEOUT
	// sets its seconds.
	Timeout time.Duration
	// LogBodies adds what is sent and received to the log, without the
	// secrets. PARDAKHT_LOG_BODIES sets it.
	LogBodies bool
	// Store keeps payments and their events in two tables. PARDAKHT_STORE sets
	// it.
	Store bool
}

// New returns the package with the gateways that the application uses. The
// same kind of gateway can be there twice under two names.
func New(gateways ...Gateway) *Pardakht { return &Pardakht{gateways: gateways} }

// Configure changes the settings after they are read from the environment.
func (p *Pardakht) Configure(change func(*Config)) *Pardakht {
	p.change = append(p.change, change)

	return p
}

// Register adds the package to an application.
func (p *Pardakht) Register(app *laravel.Registrar) error {
	env := app.Env()
	p.named = make(map[string]Gateway, len(p.gateways))
	for _, gateway := range p.gateways {
		if err := gateway.Configure(env); err != nil {
			return err
		}
		name := gateway.Info().Name
		if _, twice := p.named[name]; twice {
			return fmt.Errorf("pardakht: two gateways have the name %q", name)
		}
		p.named[name] = gateway
	}
	if len(p.gateways) == 0 {
		return fmt.Errorf("pardakht: New needs a gateway")
	}

	first := max(slices.IndexFunc(p.gateways, func(gateway Gateway) bool { return gateway.Info().Kind != Services }), 0)
	p.config = Config{
		Default:   env.String("PARDAKHT_GATEWAY", p.gateways[first].Info().Name),
		Timeout:   time.Duration(env.Int("PARDAKHT_TIMEOUT", 30)) * time.Second,
		LogBodies: env.Bool("PARDAKHT_LOG_BODIES", false),
		Store:     env.Bool("PARDAKHT_STORE", false),
	}
	for _, change := range p.change {
		change(&p.config)
	}
	if p.named[p.config.Default] == nil {
		return fmt.Errorf("pardakht: the default gateway %q is not in New", p.config.Default)
	}
	if p.config.Store {
		app.Migrations(migrations...)
	}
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

// Err returns an error with the required variables that are not set.
func (s *Settings) Err() error {
	if len(s.missing) == 0 {
		return nil
	}
	slices.Sort(s.missing)

	return fmt.Errorf("pardakht: set %s in .env", strings.Join(s.missing, ", "))
}

func envName(name string) string { return strings.ToUpper(strings.ReplaceAll(name, "-", "_")) }
