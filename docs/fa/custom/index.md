# افزودن درگاه پرداخت دلخواه

درگاهی را که در پکیج نیست اضافه کنید، با همان قفل، لاگ، ایونت و وضعیت‌ها.

اگر درگاه شما در پکیج نیست، می‌توانید آن را اضافه کنید. قفل، لاگ، ایونت و وضعیت‌های پکیج برای آن هم کار می‌کنند.

## نوشتن درگاه

هر درگاه سه متد دارد. `info` آن را معرفی می‌کند، `start` پرداخت را شروع می‌کند و `verify` پرداخت را تایید می‌کند:


```go
type MyBank struct{ Terminal string }

func (b *MyBank) Info() pardakht.Info {
	return pardakht.Info{Name: "mybank", Title: "بانک من", Kind: pardakht.Bank}
}

func (b *MyBank) Configure(env *config.Env) error {
	b.Terminal = env.Require("MYBANK_TERMINAL")

	return nil
}

func (b *MyBank) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	res, err := pardakht.Send(ctx, pardakht.Request{
		URL:  "https://mybank.example/token",
		JSON: map[string]any{"terminal": b.Terminal, "amount": order.Amount, "callback": order.CallbackURL},
	})
	if err != nil {
		return pardakht.Payment{}, err
	}
	if code := res.Text("code"); code != "0" {
		return pardakht.Payment{}, res.Fail(codes, code, res.Text("message"))
	}

	return pardakht.Payment{
		Token:       res.Text("token"),
		RedirectURL: "https://mybank.example/pay/" + res.Text("token"),
	}, nil
}

func (b *MyBank) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	// ...
	payment.Status = pardakht.StatusPaid

	return payment, nil
}

var codes = map[string]pardakht.Code{"17": pardakht.Canceled, "51": pardakht.InvalidIP}
```

```rust
#[derive(Default)]
pub struct MyBank {
    terminal: String,
}

#[async_trait]
impl Gateway for MyBank {
    fn info(&self) -> Info {
        Info::new("", "mybank", "بانک من", Kind::Bank)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        setting(&mut self.terminal, env, "mybank", "TERMINAL"); // MYBANK_TERMINAL
        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({ "terminal": self.terminal, "amount": order.amount, "callback": order.callback_url });
        let res = client.send(Request::post("https://mybank.example/token").json(body)).await?;
        let bank_code = res.text(["code"]);
        if bank_code != "0" {
            return Err(res.failure(code(&bank_code), bank_code, res.text(["message"])));
        }
        payment.token = res.text(["token"]);
        payment.redirect_url = format!("https://mybank.example/pay/{}", payment.token);

        Ok(())
    }

    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        // ...
        payment.status = Status::Paid;

        Ok(())
    }
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "17" => Code::Canceled,
        "51" => Code::InvalidIp,
        _ => return None,
    })
}
```

```php
use Negahi\Pardakht\Gateways\Driver;

final class MyBank extends Driver
{
    public const REQUIRED = ['terminal'];

    private const CODES = [17 => Code::Canceled, 51 => Code::InvalidIp];

    public function info(): Info
    {
        return new Info($this->name, 'بانک من', Kind::Bank);
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->client->send('https://mybank.example/token', [
            'terminal' => $this->setting('terminal'),
            'amount' => $order->amount->rials,
            'callback' => $order->callbackUrl,
        ]);
        if ($res->text('code') !== '0') {
            throw $res->failure(self::CODES, $res->text('code'), $res->text('message'));
        }
        $payment->token = $res->text('token');
        $payment->redirectUrl = "https://mybank.example/pay/$payment->token";
    }

    public function verify(Payment $payment, ?Callback $callback): void
    {
        // ...
        $payment->status = Status::Paid;
    }
}
```


## ثبت درگاه

در Go و Rust، درگاه را به فهرست درگاه‌های برنامه اضافه کنید. در PHP، یک مورد به `gateways` در `config/pardakht.php` اضافه کنید و کلاس خود را به عنوان `driver` آن بنویسید. درگاه زمانی فعال است که تنظیمات `REQUIRED` مقدار داشته باشند.

برای [حساب‌های دیتابیس](../several/#accounts):

- در Go، آن را به map خروجی `drivers.All()` اضافه کنید.
- در Rust، متد `.driver("mybank", |name| MyBank { name, ..Default::default() })` را فراخوانی کنید. `info` باید همان نام را برگرداند.
- در PHP، کلاس خود را به عنوان `driver` حساب بنویسید.

## پشتیبانی از عملیات دیگر

برای استرداد، لغو، وضعیت، استعلام و واریز، interface مربوط را در Go و PHP یا متد مربوط از trait را در Rust پیاده‌سازی کنید. اگر بانک شما به فرم POST نیاز دارد، `redirect_fields` را پر کنید تا `redirect` صفحه‌ی آن را بسازد. اگر درگاه شما [پرداخت‌کننده](../payer/index.md) را بررسی می‌کند، بررسی‌ها را در `payer_checks` متد `info` بنویسید.

