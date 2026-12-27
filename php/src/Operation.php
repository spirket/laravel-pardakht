<?php

namespace Negahi\Pardakht;

/** What was asked of a gateway, as logs and events name it. */
enum Operation: string
{
    case Start = 'start';
    case Verify = 'verify';
    case Settle = 'settle';
    case Reverse = 'reverse';
    case Refund = 'refund';
    case Deliver = 'deliver';
    case Update = 'update';
    case Status = 'status';
    case RefundStatus = 'refund_status';
    case Eligible = 'eligible';
    case Account = 'account';
    case Match = 'match';
    case Identity = 'identity';
    case Address = 'address';
    case Photos = 'photos';
    case Foreigner = 'foreigner';
    case Company = 'company';
    case Signers = 'signers';
    case Balance = 'balance';
    case Payout = 'payout';
    case PayoutStatus = 'payout_status';
    case CancelPayout = 'cancel_payout';

    /** Whether it is of a payment or a payout that started, so an account that is turned off still does it. */
    public function continues(): bool
    {
        return in_array($this, [
            self::Verify, self::Settle, self::Reverse, self::Refund, self::Deliver, self::Update, self::Status,
            self::RefundStatus, self::PayoutStatus, self::CancelPayout,
        ], true);
    }

    /** Whether the operation changes something at the gateway. */
    public function changes(): bool
    {
        return ! in_array($this, [
            self::Status, self::RefundStatus, self::Eligible, self::Account, self::Match, self::Identity, self::Address,
            self::Photos, self::Foreigner, self::Company, self::Signers, self::Balance, self::PayoutStatus,
        ], true);
    }
}
