<?php

namespace Negahi\Pardakht;

/** What a gateway can make sure of before it takes the money. */
enum PayerCheck: string
{
    /** The card is of the person with this national code. */
    case NationalCode = 'national_code';
    /** The card is of the owner of this mobile number. */
    case Mobile = 'mobile';
    /** Only one card can pay. With more allowed cards, the gateway isn't told. */
    case Card = 'card';
    /** Only the allowed cards can pay, however many. */
    case Cards = 'cards';
}
